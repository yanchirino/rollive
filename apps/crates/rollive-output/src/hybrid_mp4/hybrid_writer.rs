use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use rollive_media::units::MS_PER_SECOND;

use super::annex_b::to_length_prefixed;
use super::box_writer::BoxWriter;
use super::chapter_track::chapter_track;
use super::final_moov::{final_moov, init_moov};
use super::fragment::{fragment, payload};
use super::header_patch::mdat_header;
use super::hybrid_flavor::HybridFlavor;
use super::sample_entries::sample_entries;
use super::track_kind::TrackKind;
use super::track_state::TrackState;
use crate::error::OutputError;
use crate::marker::Marker;
use crate::stream_spec::StreamSpec;
use crate::track::Track;
use crate::track_packet::TrackPacket;

const PLACEHOLDER_SIZE: u32 = 16;
const MINOR_VERSION: u32 = 0x200;
const MP4_BRANDS: [&[u8; 4]; 4] = [b"isom", b"iso2", b"iso6", b"mp41"];
const MOV_BRAND: &[u8; 4] = b"qt  ";
/// Audio-only files have no keyframes to cut at, so fragments close after this much media.
const AUDIO_FRAGMENT_MS: u64 = 1000;

/// MP4/MOV written as playable fragments while recording and finished in place: the full index
/// is appended and the header placeholder becomes an `mdat` spanning everything before it, so
/// stopping never copies the media.
#[derive(Debug)]
pub(crate) struct HybridWriter {
    file: BufWriter<File>,
    flavor: HybridFlavor,
    tracks: Vec<TrackState>,
    placeholder: u64,
    position: u64,
    sequence: u32,
    comment: Option<String>,
}

impl HybridWriter {
    pub fn create(
        path: &Path,
        flavor: HybridFlavor,
        specs: &[StreamSpec],
        comment: Option<&str>,
    ) -> Result<Self, OutputError> {
        let entries = sample_entries(specs, flavor)?;
        let tracks: Vec<TrackState> = specs
            .iter()
            .zip(entries)
            .zip(1_u32..)
            .map(|((spec, entry), id)| TrackState {
                kind: match spec.track {
                    Track::Video => TrackKind::Video,
                    Track::Audio(_) => TrackKind::Audio,
                },
                track: Some(spec.track),
                id,
                entry,
                title: spec.title.clone(),
                timescale: u32::try_from(spec.time_base.denominator())
                    .unwrap_or(1)
                    .max(1),
                tick: i64::from(spec.time_base.numerator().max(1)),
                first_dts: None,
                pending: Vec::new(),
                index: Vec::new(),
                chunks: Vec::new(),
                decoded: 0,
                lead_ms: 0,
            })
            .collect();
        let mut head = BoxWriter::default();
        let ftyp = head.begin(*b"ftyp");
        match flavor {
            HybridFlavor::Mp4 => {
                head.bytes(MP4_BRANDS[0]);
                head.u32(MINOR_VERSION);
                for brand in MP4_BRANDS {
                    head.bytes(brand);
                }
            }
            HybridFlavor::Mov => {
                head.bytes(MOV_BRAND);
                head.u32(MINOR_VERSION);
                head.bytes(MOV_BRAND);
            }
        }
        head.end(ftyp);
        let placeholder = head.len() as u64;
        head.u32(PLACEHOLDER_SIZE);
        head.bytes(flavor.placeholder());
        head.u64(0);
        head.bytes(&init_moov(&tracks, flavor));
        let mut file = BufWriter::new(File::create(path)?);
        file.write_all(&head.bytes)?;
        Ok(Self {
            file,
            flavor,
            tracks,
            placeholder,
            position: head.len() as u64,
            sequence: 0,
            comment: comment.map(str::to_string),
        })
    }

    /// File bytes so far, counting what the open fragment will add.
    pub fn bytes_written(&self) -> u64 {
        let pending: usize = self
            .tracks
            .iter()
            .flat_map(|t| &t.pending)
            .map(|s| s.data.len())
            .sum();
        self.position + pending as u64
    }

    pub fn write(&mut self, packet: &TrackPacket) -> Result<(), OutputError> {
        let Some(index) = self
            .tracks
            .iter()
            .position(|t| t.track == Some(packet.track))
        else {
            return Ok(());
        };
        let has_video = self.tracks.iter().any(TrackState::is_video);
        let keyframe = packet.is_video_key();
        if (keyframe || (!has_video && self.audio_due())) && self.has_pending() {
            self.flush(false)?;
        }
        let track = &mut self.tracks[index];
        let dts = packet.packet.dts().or(packet.packet.pts()).unwrap_or(0);
        let pts = packet.packet.pts().unwrap_or(dts);
        let data = packet.packet.data().unwrap_or_default();
        let data = if track.is_video() {
            to_length_prefixed(data)
        } else {
            data.to_vec()
        };
        let offset = i32::try_from((pts - dts) * track.tick).unwrap_or(0);
        track.push(
            data,
            dts * track.tick,
            offset,
            packet.packet.is_key() || !track.is_video(),
        );
        Ok(())
    }

    fn has_pending(&self) -> bool {
        self.tracks.iter().any(|t| !t.pending.is_empty())
    }

    fn audio_due(&self) -> bool {
        self.tracks.iter().any(|t| {
            let (Some(first), Some(last)) = (t.pending.first(), t.pending.last()) else {
                return false;
            };
            let span = u64::try_from(last.dts - first.dts).unwrap_or(0);
            span * MS_PER_SECOND >= AUDIO_FRAGMENT_MS * u64::from(t.timescale)
        })
    }

    fn flush(&mut self, all: bool) -> Result<(), OutputError> {
        let ready: Vec<_> = self.tracks.iter_mut().map(|t| t.take_ready(all)).collect();
        if ready.iter().all(Vec::is_empty) {
            return Ok(());
        }
        self.sequence += 1;
        let header = fragment(&mut self.tracks, &ready, self.sequence, self.position);
        self.file.write_all(&header)?;
        self.position += header.len() as u64;
        for data in payload(&ready) {
            self.file.write_all(data)?;
            self.position += data.len() as u64;
        }
        Ok(())
    }

    /// Writes the last fragment, `markers` as chapters and the full index, then turns the
    /// placeholder into the `mdat` header.
    pub fn finish(mut self, markers: &[Marker]) -> Result<(), OutputError> {
        self.flush(true)?;
        let mut tracks = std::mem::take(&mut self.tracks);
        if !markers.is_empty() {
            let id = u32::try_from(tracks.len() + 1).unwrap_or(u32::MAX);
            let duration_ms = tracks
                .iter()
                .map(|t| {
                    i64::try_from(t.duration() * MS_PER_SECOND / u64::from(t.timescale.max(1)))
                        .unwrap_or(0)
                })
                .max()
                .unwrap_or(0);
            let (chapters, data) =
                chapter_track(markers, id, self.position, duration_ms, self.flavor);
            self.file.write_all(&data)?;
            self.position += data.len() as u64;
            tracks.push(chapters);
        }
        let data_end = self.position;
        let moov = final_moov(&tracks, self.flavor, self.comment.as_deref());
        self.file.write_all(&moov)?;
        self.file.seek(SeekFrom::Start(self.placeholder))?;
        self.file
            .write_all(&mdat_header(data_end - self.placeholder))?;
        self.file.flush()?;
        self.file.get_ref().sync_all()?;
        Ok(())
    }
}

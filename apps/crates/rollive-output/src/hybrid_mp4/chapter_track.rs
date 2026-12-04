use super::box_writer::BoxWriter;
use super::hybrid_flavor::HybridFlavor;
use super::sample_entries::SampleEntry;
use super::track_kind::TrackKind;
use super::track_state::{IndexedSample, TrackState};
use crate::marker::Marker;

const TIMESCALE: u32 = 1000;
const FONT: &[u8] = b"Serif";
const FONT_SIZE: u8 = 18;
const WHITE: u32 = 0xffff_ffff;
const MIN_DURATION_MS: i64 = 1;

/// A text track with one sample per marker, stored at `offset`: each sample is the title as a
/// 16-bit length plus UTF-8, which is how chapter readers expect it, and an empty edit holds the
/// first one back to its time. Returns the track and the sample bytes to write there.
pub fn chapter_track(
    markers: &[Marker],
    id: u32,
    offset: u64,
    duration_ms: i64,
    flavor: HybridFlavor,
) -> (TrackState, Vec<u8>) {
    let mut data = Vec::new();
    let mut index = Vec::new();
    let mut at = offset;
    for (n, marker) in markers.iter().enumerate() {
        let end = markers
            .get(n + 1)
            .map_or(duration_ms, |next| next.at_ms)
            .max(marker.at_ms + MIN_DURATION_MS);
        let title = &marker.title.as_bytes()[..marker.title.len().min(usize::from(u16::MAX))];
        let start = data.len();
        data.extend_from_slice(&u16::try_from(title.len()).unwrap_or(u16::MAX).to_be_bytes());
        data.extend_from_slice(title);
        let size = u32::try_from(data.len() - start).unwrap_or(u32::MAX);
        index.push(IndexedSample {
            offset: at,
            size,
            duration: u32::try_from(end - marker.at_ms).unwrap_or(u32::MAX),
            cts_offset: 0,
            key: true,
        });
        at += u64::from(size);
    }
    let lead_ms = u64::try_from(markers.first().map_or(0, |m| m.at_ms)).unwrap_or(0);
    let count = u32::try_from(index.len()).unwrap_or(u32::MAX);
    let track = TrackState {
        kind: TrackKind::Chapters,
        track: None,
        id,
        entry: SampleEntry {
            stsd: stsd(flavor),
            width: 0,
            height: 0,
        },
        title: None,
        timescale: TIMESCALE,
        tick: 1,
        first_dts: Some(0),
        pending: Vec::new(),
        decoded: index.iter().map(|s| u64::from(s.duration)).sum(),
        index,
        chunks: vec![(offset, count)],
        lead_ms,
    };
    (track, data)
}

fn stsd(flavor: HybridFlavor) -> Vec<u8> {
    let mut w = BoxWriter::default();
    let stsd = w.begin_full(*b"stsd", 0, 0);
    w.u32(1);
    match flavor {
        HybridFlavor::Mp4 => {
            let entry = w.begin(*b"tx3g");
            w.zeros(6);
            w.u16(1);
            w.u32(0);
            w.u8(1);
            w.u8(u8::MAX);
            w.u32(0);
            w.zeros(8);
            w.u16(0);
            w.u16(0);
            w.u16(1);
            w.u8(0);
            w.u8(FONT_SIZE);
            w.u32(WHITE);
            let ftab = w.begin(*b"ftab");
            w.u16(1);
            w.u16(1);
            w.u8(u8::try_from(FONT.len()).unwrap_or(u8::MAX));
            w.bytes(FONT);
            w.end(ftab);
            w.end(entry);
        }
        HybridFlavor::Mov => {
            let entry = w.begin(*b"text");
            w.zeros(6);
            w.u16(1);
            w.zeros(4 + 4 + 6 + 8 + 8);
            w.u16(1);
            w.u16(0);
            w.u8(0);
            w.u16(0);
            w.zeros(6);
            w.u8(u8::try_from(FONT.len()).unwrap_or(u8::MAX));
            w.bytes(FONT);
            w.end(entry);
        }
    }
    w.end(stsd);
    w.bytes
}

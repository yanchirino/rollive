use super::box_writer::BoxWriter;
use super::hybrid_flavor::HybridFlavor;
use super::track_kind::TrackKind;
use super::track_state::{IndexedSample, TrackState};

const MOVIE_TIMESCALE: u32 = 1000;
const UNITY: u32 = 0x0001_0000;
const MATRIX: [u32; 9] = [UNITY, 0, 0, 0, UNITY, 0, 0, 0, 0x4000_0000];
const UNDETERMINED_LANGUAGE: u16 = 0x55c4;
const FULL_VOLUME: u16 = 0x0100;
const TRACK_ENABLED_IN_MOVIE: u32 = 0x3;
const TRACK_IN_MOVIE: u32 = 0x2;
const SELF_CONTAINED: u32 = 0x1;
const MOV_HANDLER_COMPONENT: &[u8; 4] = b"mhlr";
const COMMENT: &[u8; 4] = b"\xa9cmt";

/// The complete `moov` written at the end of a hybrid file: every track indexes the samples
/// already sitting in the fragments, chapters reference their own track and `comment` tags the
/// file.
pub fn final_moov(tracks: &[TrackState], flavor: HybridFlavor, comment: Option<&str>) -> Vec<u8> {
    moov(tracks, flavor, comment, false)
}

/// The fragmented `moov` written up front: empty sample tables plus the track defaults.
pub fn init_moov(tracks: &[TrackState], flavor: HybridFlavor) -> Vec<u8> {
    moov(tracks, flavor, None, true)
}

fn moov(
    tracks: &[TrackState],
    flavor: HybridFlavor,
    comment: Option<&str>,
    fragmented: bool,
) -> Vec<u8> {
    let mut w = BoxWriter::default();
    let moov = w.begin(*b"moov");
    let duration = if fragmented {
        0
    } else {
        tracks
            .iter()
            .map(|t| movie_duration(t) + t.lead_ms)
            .max()
            .unwrap_or(0)
    };
    let mvhd = w.begin_full(*b"mvhd", 1, 0);
    w.u64(0);
    w.u64(0);
    w.u32(MOVIE_TIMESCALE);
    w.u64(duration);
    w.u32(UNITY);
    w.u16(FULL_VOLUME);
    w.zeros(10);
    for value in MATRIX {
        w.u32(value);
    }
    w.zeros(24);
    w.u32(tracks.iter().map(|t| t.id).max().unwrap_or(0) + 1);
    w.end(mvhd);
    let chapters = tracks
        .iter()
        .find(|t| t.kind == TrackKind::Chapters)
        .map(|t| t.id);
    for (index, track) in tracks.iter().enumerate() {
        let reference = chapters.filter(|_| index == 0);
        trak(&mut w, track, flavor, fragmented, reference);
    }
    if fragmented {
        let mvex = w.begin(*b"mvex");
        for track in tracks {
            let trex = w.begin_full(*b"trex", 0, 0);
            w.u32(track.id);
            w.u32(1);
            w.zeros(12);
            w.end(trex);
        }
        w.end(mvex);
    }
    if let Some(comment) = comment {
        let udta = w.begin(*b"udta");
        let tag = w.begin(*COMMENT);
        w.u16(u16::try_from(comment.len()).unwrap_or(u16::MAX));
        w.u16(UNDETERMINED_LANGUAGE);
        w.bytes(comment.as_bytes());
        w.end(tag);
        w.end(udta);
    }
    w.end(moov);
    w.bytes
}

fn movie_duration(track: &TrackState) -> u64 {
    track.duration() * u64::from(MOVIE_TIMESCALE) / u64::from(track.timescale.max(1))
}

fn trak(
    w: &mut BoxWriter,
    track: &TrackState,
    flavor: HybridFlavor,
    fragmented: bool,
    chapters: Option<u32>,
) {
    let trak_box = w.begin(*b"trak");
    let tkhd_flags = if track.kind == TrackKind::Chapters {
        TRACK_IN_MOVIE
    } else {
        TRACK_ENABLED_IN_MOVIE
    };
    let tkhd = w.begin_full(*b"tkhd", 1, tkhd_flags);
    w.u64(0);
    w.u64(0);
    w.u32(track.id);
    w.u32(0);
    w.u64(if fragmented { 0 } else { movie_duration(track) });
    w.zeros(8);
    w.u16(0);
    w.u16(0);
    w.u16(if track.kind == TrackKind::Audio {
        FULL_VOLUME
    } else {
        0
    });
    w.u16(0);
    for value in MATRIX {
        w.u32(value);
    }
    w.u32(track.entry.width << 16);
    w.u32(track.entry.height << 16);
    w.end(tkhd);
    if let Some(id) = chapters {
        let tref = w.begin(*b"tref");
        let chap = w.begin(*b"chap");
        w.u32(id);
        w.end(chap);
        w.end(tref);
    }
    let edits = edits(track);
    if !fragmented && !edits.is_empty() {
        let edit_box = w.begin(*b"edts");
        let elst = w.begin_full(*b"elst", 1, 0);
        w.u32(u32::try_from(edits.len()).unwrap_or(u32::MAX));
        for (duration, media_time) in edits {
            w.u64(duration);
            w.u64(media_time.cast_unsigned());
            w.u16(1);
            w.u16(0);
        }
        w.end(elst);
        w.end(edit_box);
    }
    let mdia = w.begin(*b"mdia");
    let mdhd = w.begin_full(*b"mdhd", 1, 0);
    w.u64(0);
    w.u64(0);
    w.u32(track.timescale);
    w.u64(if fragmented { 0 } else { track.duration() });
    w.u16(UNDETERMINED_LANGUAGE);
    w.u16(0);
    w.end(mdhd);
    handler(w, track, flavor);
    let minf = w.begin(*b"minf");
    match track.kind {
        TrackKind::Video => {
            let vmhd = w.begin_full(*b"vmhd", 0, 1);
            w.zeros(8);
            w.end(vmhd);
        }
        TrackKind::Audio => {
            let smhd = w.begin_full(*b"smhd", 0, 0);
            w.zeros(4);
            w.end(smhd);
        }
        TrackKind::Chapters => {
            let nmhd = w.begin_full(*b"nmhd", 0, 0);
            w.end(nmhd);
        }
    }
    let dinf = w.begin(*b"dinf");
    let dref = w.begin_full(*b"dref", 0, 0);
    w.u32(1);
    let url = w.begin_full(*b"url ", 0, SELF_CONTAINED);
    w.end(url);
    w.end(dref);
    w.end(dinf);
    let stbl = w.begin(*b"stbl");
    w.bytes(&track.entry.stsd);
    let samples: &[IndexedSample] = if fragmented { &[] } else { &track.index };
    sample_tables(w, track, samples);
    w.end(stbl);
    w.end(minf);
    w.end(mdia);
    w.end(trak_box);
}

/// Edit list entries `(movie duration, media time)`: an empty edit for a late first sample
/// (media time -1) and, for video, the start shifted past the reordering delay.
fn edits(track: &TrackState) -> Vec<(u64, i64)> {
    const EMPTY: i64 = -1;
    let first_offset = track.index.first().map_or(0, |s| s.cts_offset);
    let mut edits = Vec::new();
    if track.lead_ms > 0 {
        edits.push((track.lead_ms, EMPTY));
    }
    if track.kind == TrackKind::Video && first_offset > 0 {
        edits.push((movie_duration(track), i64::from(first_offset)));
    } else if !edits.is_empty() {
        edits.push((movie_duration(track), 0));
    }
    edits
}

fn handler(w: &mut BoxWriter, track: &TrackState, flavor: HybridFlavor) {
    let hdlr = w.begin_full(*b"hdlr", 0, 0);
    match flavor {
        HybridFlavor::Mp4 => w.u32(0),
        HybridFlavor::Mov => w.bytes(MOV_HANDLER_COMPONENT),
    }
    w.bytes(track.kind.handler());
    w.zeros(12);
    let name = track.title.as_deref().unwrap_or(track.kind.default_name());
    match flavor {
        HybridFlavor::Mp4 => {
            w.bytes(name.as_bytes());
            w.u8(0);
        }
        HybridFlavor::Mov => {
            let bytes = &name.as_bytes()[..name.len().min(usize::from(u8::MAX))];
            w.u8(u8::try_from(bytes.len()).unwrap_or(u8::MAX));
            w.bytes(bytes);
        }
    }
    w.end(hdlr);
}

fn sample_tables(w: &mut BoxWriter, track: &TrackState, samples: &[IndexedSample]) {
    let stts = w.begin_full(*b"stts", 0, 0);
    let deltas = runs(samples.iter().map(|s| s.duration));
    w.u32(u32::try_from(deltas.len()).unwrap_or(u32::MAX));
    for (count, delta) in deltas {
        w.u32(count);
        w.u32(delta);
    }
    w.end(stts);
    if samples.iter().any(|s| s.cts_offset != 0) {
        let negative = samples.iter().any(|s| s.cts_offset < 0);
        let ctts = w.begin_full(*b"ctts", u8::from(negative), 0);
        let offsets = runs(samples.iter().map(|s| s.cts_offset));
        w.u32(u32::try_from(offsets.len()).unwrap_or(u32::MAX));
        for (count, offset) in offsets {
            w.u32(count);
            w.i32(offset);
        }
        w.end(ctts);
    }
    if track.kind == TrackKind::Video && samples.iter().any(|s| !s.key) {
        let sync_box = w.begin_full(*b"stss", 0, 0);
        let keys: Vec<u32> = (1_u32..)
            .zip(samples)
            .filter(|(_, s)| s.key)
            .map(|(n, _)| n)
            .collect();
        w.u32(u32::try_from(keys.len()).unwrap_or(u32::MAX));
        for key in keys {
            w.u32(key);
        }
        w.end(sync_box);
    }
    let stsz = w.begin_full(*b"stsz", 0, 0);
    w.u32(0);
    w.u32(u32::try_from(samples.len()).unwrap_or(u32::MAX));
    for sample in samples {
        w.u32(sample.size);
    }
    w.end(stsz);
    let chunks: &[(u64, u32)] = if samples.is_empty() {
        &[]
    } else {
        &track.chunks
    };
    let chunk_box = w.begin_full(*b"stsc", 0, 0);
    let mut entries: Vec<(u32, u32)> = Vec::new();
    for (number, (_, count)) in (1_u32..).zip(chunks) {
        if entries.last().is_none_or(|(_, last)| last != count) {
            entries.push((number, *count));
        }
    }
    w.u32(u32::try_from(entries.len()).unwrap_or(u32::MAX));
    for (first, count) in entries {
        w.u32(first);
        w.u32(count);
        w.u32(1);
    }
    w.end(chunk_box);
    let offsets: Vec<u64> = chunks.iter().map(|(offset, _)| *offset).collect();
    w.bytes(&offsets_box(&offsets));
}

/// `stco`, or `co64` once any chunk starts past 4 GiB.
pub fn offsets_box(offsets: &[u64]) -> Vec<u8> {
    let mut w = BoxWriter::default();
    let wide = offsets.iter().any(|o| *o > u64::from(u32::MAX));
    let start = w.begin_full(if wide { *b"co64" } else { *b"stco" }, 0, 0);
    w.u32(u32::try_from(offsets.len()).unwrap_or(u32::MAX));
    for offset in offsets {
        if wide {
            w.u64(*offset);
        } else {
            w.u32(u32::try_from(*offset).unwrap_or(u32::MAX));
        }
    }
    w.end(start);
    w.bytes
}

fn runs<T: PartialEq + Copy>(values: impl Iterator<Item = T>) -> Vec<(u32, T)> {
    let mut runs: Vec<(u32, T)> = Vec::new();
    for value in values {
        match runs.last_mut() {
            Some((count, last)) if *last == value => *count += 1,
            _ => runs.push((1, value)),
        }
    }
    runs
}

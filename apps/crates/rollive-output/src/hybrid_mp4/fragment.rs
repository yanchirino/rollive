use super::box_writer::BoxWriter;
use super::track_state::{IndexedSample, PendingSample, TrackState};

const BASE_IS_MOOF: u32 = 0x02_0000;
/// Data offset, then per-sample duration, size, flags and composition offset.
const TRUN_FIELDS: u32 = 0x0f01;
const SYNC_SAMPLE: u32 = 0x0200_0000;
const NON_SYNC_SAMPLE: u32 = 0x0101_0000;
const MDAT_HEADER: usize = 8;

/// Builds the `moof` and `mdat` header of a fragment holding `ready[i]` samples of `tracks[i]`,
/// written at file `position` and followed by [`payload`]; each track's index, chunks and decode
/// time advance to include them.
pub fn fragment(
    tracks: &mut [TrackState],
    ready: &[Vec<PendingSample>],
    sequence: u32,
    position: u64,
) -> Vec<u8> {
    let mut w = BoxWriter::default();
    let moof = w.begin(*b"moof");
    let mfhd = w.begin_full(*b"mfhd", 0, 0);
    w.u32(sequence);
    w.end(mfhd);
    let mut offset_fields = Vec::new();
    for (track, samples) in tracks.iter().zip(ready) {
        if samples.is_empty() {
            continue;
        }
        let traf = w.begin(*b"traf");
        let tfhd = w.begin_full(*b"tfhd", 0, BASE_IS_MOOF);
        w.u32(track.id);
        w.end(tfhd);
        let tfdt = w.begin_full(*b"tfdt", 1, 0);
        w.u64(track.decoded);
        w.end(tfdt);
        let trun = w.begin_full(*b"trun", 1, TRUN_FIELDS);
        w.u32(u32::try_from(samples.len()).unwrap_or(u32::MAX));
        offset_fields.push(w.len());
        w.i32(0);
        for sample in samples {
            w.u32(sample.duration.unwrap_or(1));
            w.u32(u32::try_from(sample.data.len()).unwrap_or(u32::MAX));
            w.u32(if sample.key {
                SYNC_SAMPLE
            } else {
                NON_SYNC_SAMPLE
            });
            w.i32(sample.cts_offset);
        }
        w.end(trun);
        w.end(traf);
    }
    w.end(moof);
    let moof_size = w.len();
    let data_size: usize = ready.iter().flatten().map(|s| s.data.len()).sum();
    let mut data_at = moof_size + MDAT_HEADER;
    let mut fields = offset_fields.into_iter();
    for (track, samples) in tracks.iter_mut().zip(ready) {
        if samples.is_empty() {
            continue;
        }
        if let Some(field) = fields.next() {
            let offset = i32::try_from(data_at).unwrap_or(i32::MAX);
            w.bytes[field..field + 4].copy_from_slice(&offset.to_be_bytes());
        }
        let chunk_start = position + data_at as u64;
        track.chunks.push((
            chunk_start,
            u32::try_from(samples.len()).unwrap_or(u32::MAX),
        ));
        let mut at = chunk_start;
        for sample in samples {
            let size = u32::try_from(sample.data.len()).unwrap_or(u32::MAX);
            let duration = sample.duration.unwrap_or(1);
            track.index.push(IndexedSample {
                offset: at,
                size,
                duration,
                cts_offset: sample.cts_offset,
                key: sample.key,
            });
            track.decoded += u64::from(duration);
            at += u64::from(size);
        }
        data_at += samples.iter().map(|s| s.data.len()).sum::<usize>();
    }
    let mdat_size = u32::try_from(MDAT_HEADER + data_size).unwrap_or(u32::MAX);
    w.u32(mdat_size);
    w.bytes(b"mdat");
    w.bytes
}

/// The sample payloads of a fragment in `mdat` order.
pub fn payload(ready: &[Vec<PendingSample>]) -> impl Iterator<Item = &[u8]> {
    ready.iter().flatten().map(|s| s.data.as_slice())
}

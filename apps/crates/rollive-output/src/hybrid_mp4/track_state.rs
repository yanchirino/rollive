use rollive_media::units::MS_PER_SECOND;

use super::sample_entries::SampleEntry;
use super::track_kind::TrackKind;
use crate::track::Track;

/// A sample waiting for the next fragment; its duration is known once the following sample of
/// the track arrives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSample {
    pub data: Vec<u8>,
    pub dts: i64,
    pub cts_offset: i32,
    pub key: bool,
    pub duration: Option<u32>,
}

/// One written sample as the final index lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexedSample {
    pub offset: u64,
    pub size: u32,
    pub duration: u32,
    pub cts_offset: i32,
    pub key: bool,
}

/// Everything the writer keeps per track: its description, timescale, the samples of the
/// current fragment and the index of every sample written so far.
#[derive(Debug, Clone)]
pub struct TrackState {
    pub kind: TrackKind,
    /// The packet track routed here; the chapter track takes none.
    pub track: Option<Track>,
    pub id: u32,
    pub entry: SampleEntry,
    pub title: Option<String>,
    pub timescale: u32,
    /// Timescale ticks per time-base unit of the incoming packets.
    pub tick: i64,
    pub first_dts: Option<i64>,
    pub pending: Vec<PendingSample>,
    pub index: Vec<IndexedSample>,
    /// File offset and sample count of each contiguous run written.
    pub chunks: Vec<(u64, u32)>,
    pub decoded: u64,
    /// Empty time before the first sample, in milliseconds.
    pub lead_ms: u64,
}

impl TrackState {
    pub fn is_video(&self) -> bool {
        self.kind == TrackKind::Video
    }

    /// Queues a sample at `dts` timescale ticks, closing the duration of the one before.
    pub fn push(&mut self, data: Vec<u8>, dts: i64, cts_offset: i32, key: bool) {
        if self.first_dts.is_none() {
            self.first_dts = Some(dts);
            let start = u64::try_from(dts).unwrap_or(0);
            self.decoded = start;
            self.lead_ms = start * MS_PER_SECOND / u64::from(self.timescale.max(1));
        }
        if let Some(previous) = self.pending.last_mut() {
            previous.duration = Some(u32::try_from((dts - previous.dts).max(0)).unwrap_or(0));
        }
        self.pending.push(PendingSample {
            data,
            dts,
            cts_offset,
            key,
            duration: None,
        });
    }

    /// Duration a sample without a successor gets: the last known one.
    pub fn fallback_duration(&self) -> u32 {
        self.pending
            .iter()
            .rev()
            .find_map(|s| s.duration)
            .or_else(|| self.index.last().map(|s| s.duration))
            .unwrap_or(1)
    }

    /// Samples ready to write; with `all`, the last one too, with the fallback duration.
    pub fn take_ready(&mut self, all: bool) -> Vec<PendingSample> {
        let fallback = self.fallback_duration();
        let ready = if all {
            self.pending.len()
        } else {
            self.pending
                .iter()
                .take_while(|s| s.duration.is_some())
                .count()
        };
        let mut taken: Vec<PendingSample> = self.pending.drain(..ready).collect();
        for sample in &mut taken {
            sample.duration.get_or_insert(fallback);
        }
        taken
    }

    pub fn duration(&self) -> u64 {
        self.index.iter().map(|s| u64::from(s.duration)).sum()
    }
}

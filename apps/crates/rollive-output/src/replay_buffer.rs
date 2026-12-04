use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use rollive_media::units::MICROS_PER_SECOND;
use rollive_setup::RecordingContainer;

use crate::error::OutputError;
use crate::replay_snapshot::ReplaySnapshot;
use crate::stream_spec::{StreamSpec, has_video};
use crate::track_packet::TrackPacket;

/// Container comment the library recognises saved replays by.
pub const REPLAY_TAG: &str = "rollive:replay";
const BYTES_PER_MEGABYTE: u64 = 1024 * 1024;
const MIN_KEYFRAMES: usize = 2;

/// Keeps the newest encoded packets within `seconds` and `megabytes`, always starting on a
/// keyframe and keeping at least two, so a moment can be saved after it happened.
#[derive(Debug)]
pub struct ReplayBuffer {
    specs: Vec<StreamSpec>,
    packets: VecDeque<TrackPacket>,
    max_us: i64,
    max_bytes: u64,
    bytes: u64,
    has_video: bool,
}

impl ReplayBuffer {
    pub fn new(specs: Vec<StreamSpec>, seconds: u32, megabytes: u32) -> Self {
        let has_video = has_video(&specs);
        Self {
            specs,
            packets: VecDeque::new(),
            max_us: i64::from(seconds) * MICROS_PER_SECOND,
            max_bytes: u64::from(megabytes) * BYTES_PER_MEGABYTE,
            bytes: 0,
            has_video,
        }
    }

    pub fn push(&mut self, packet: TrackPacket) {
        let starts = !self.has_video || packet.is_video_key();
        if self.packets.is_empty() && !starts {
            return;
        }
        self.bytes += packet.packet.size() as u64;
        self.packets.push_back(packet);
        self.prune();
    }

    /// Seconds held, from the first kept packet to the newest.
    #[allow(
        clippy::cast_precision_loss,
        reason = "a replay spans far less than 2^52 µs"
    )]
    pub fn held_seconds(&self) -> f64 {
        self.span_us() as f64 / MICROS_PER_SECOND as f64
    }

    pub fn held_bytes(&self) -> u64 {
        self.bytes
    }

    fn span_us(&self) -> i64 {
        let newest = self.packets.iter().map(TrackPacket::micros).max();
        match (self.packets.front(), newest) {
            (Some(first), Some(last)) => (last - first.micros()).max(0),
            _ => 0,
        }
    }

    fn is_cut(&self, packet: &TrackPacket) -> bool {
        !self.has_video || packet.is_video_key()
    }

    fn prune(&mut self) {
        loop {
            let over = (self.max_us > 0 && self.span_us() > self.max_us)
                || (self.max_bytes > 0 && self.bytes > self.max_bytes);
            let cuts: Vec<usize> = self
                .packets
                .iter()
                .enumerate()
                .filter(|(_, p)| self.is_cut(p))
                .map(|(i, _)| i)
                .collect();
            if !over || cuts.len() <= MIN_KEYFRAMES {
                return;
            }
            for packet in self.packets.drain(..cuts[1]) {
                self.bytes -= packet.packet.size() as u64;
            }
        }
    }

    /// What the buffer holds, sharing its packets, so it can be written without holding up the
    /// buffer.
    pub fn snapshot(&self) -> ReplaySnapshot {
        ReplaySnapshot {
            specs: self.specs.clone(),
            packets: self.packets.iter().cloned().collect(),
            has_video: self.has_video,
        }
    }

    /// Writes what the buffer holds as `name` (made unique) in `dir`, tagged as a replay.
    pub fn save(
        &self,
        dir: &Path,
        name: &str,
        container: RecordingContainer,
        allow_spaces: bool,
    ) -> Result<PathBuf, OutputError> {
        self.snapshot().save(dir, name, container, allow_spaces)
    }
}

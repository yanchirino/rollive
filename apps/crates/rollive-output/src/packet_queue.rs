use std::collections::VecDeque;

use crate::drop_thresholds::DropThresholds;
use crate::nal_priority::NalPriority;
use crate::track::Track;
use crate::track_packet::TrackPacket;

const MIN_PACKETS_TO_DROP: usize = 5;

/// Packets waiting for one destination. When the network falls behind, buffered video is dropped
/// by priority — B-frames first, then P-frames — never audio or keyframes, and later video is held
/// back until a packet of the dropped level arrives.
#[derive(Debug, Default)]
pub struct PacketQueue {
    packets: VecDeque<TrackPacket>,
    thresholds: DropThresholds,
    last_video_dts_us: i64,
    min_priority: NalPriority,
    dropped: u64,
}

impl PacketQueue {
    pub fn new(thresholds: DropThresholds) -> Self {
        Self {
            thresholds,
            ..Self::default()
        }
    }

    pub fn push(&mut self, packet: TrackPacket) {
        if packet.track != Track::Video {
            self.packets.push_back(packet);
            return;
        }
        self.check_to_drop(NalPriority::High, self.thresholds.bframes_us());
        self.check_to_drop(NalPriority::Highest, self.thresholds.pframes_us());
        if packet.packet.priority < self.min_priority {
            self.dropped += 1;
            return;
        }
        self.min_priority = NalPriority::Disposable;
        self.last_video_dts_us = packet.micros();
        self.packets.push_back(packet);
    }

    pub fn pop(&mut self) -> Option<TrackPacket> {
        self.packets.pop_front()
    }

    pub fn len(&self) -> usize {
        self.packets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Video waiting to be sent, from the oldest queued video packet to the newest pushed.
    pub fn buffered_us(&self) -> i64 {
        self.packets
            .iter()
            .find(|p| p.track == Track::Video)
            .map_or(0, |first| (self.last_video_dts_us - first.micros()).max(0))
    }

    /// Buffered video over the B-frame drop threshold, 0…1.
    #[allow(
        clippy::cast_precision_loss,
        reason = "durations far below 2^24 µs matter here"
    )]
    pub fn congestion(&self) -> f32 {
        (self.buffered_us() as f32 / self.thresholds.bframes_us().max(1) as f32).min(1.0)
    }

    fn check_to_drop(&mut self, keep_from: NalPriority, threshold_us: i64) {
        if self.packets.len() < MIN_PACKETS_TO_DROP {
            return;
        }
        let Some(first) = self
            .packets
            .iter()
            .find(|p| p.track == Track::Video && !p.packet.is_key())
        else {
            return;
        };
        if self.last_video_dts_us - first.micros() > threshold_us {
            self.drop_below(keep_from);
        }
    }

    fn drop_below(&mut self, keep_from: NalPriority) {
        let before = self.packets.len();
        self.packets
            .retain(|p| p.track != Track::Video || p.packet.priority >= keep_from);
        self.dropped += (before - self.packets.len()) as u64;
        self.min_priority = self.min_priority.max(keep_from);
    }
}

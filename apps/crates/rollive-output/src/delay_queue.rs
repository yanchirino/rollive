use std::collections::VecDeque;

use rollive_media::units::MS_PER_SECOND;
use rollive_setup::StreamDelay;

use crate::track_packet::TrackPacket;

/// How far a reconnect may stretch the delay; past it held packets leave anyway, so a long outage
/// cannot pile up an unbounded backlog.
const MAX_GROWTH_MS: u64 = 60_000;

/// Holds packets back for the stream delay. With `preserve`, while the destination reconnects
/// nothing leaves and the delay grows by the time spent waiting, so the stream resumes where it
/// was cut instead of jumping ahead, up to [`MAX_GROWTH_MS`] past the configured delay.
#[derive(Debug)]
pub struct DelayQueue {
    active_ms: u64,
    limit_ms: u64,
    preserve: bool,
    packets: VecDeque<(u64, TrackPacket)>,
}

impl DelayQueue {
    pub fn new(delay: StreamDelay) -> Self {
        let active_ms = u64::from(delay.seconds) * MS_PER_SECOND;
        Self {
            active_ms,
            limit_ms: active_ms + MAX_GROWTH_MS,
            preserve: delay.preserve,
            packets: VecDeque::new(),
        }
    }

    /// The delay applied now, grown by reconnects when preserving.
    pub fn active_ms(&self) -> u64 {
        self.active_ms
    }

    pub fn len(&self) -> usize {
        self.packets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }

    pub fn push(&mut self, packet: TrackPacket, now_ms: u64) {
        self.packets.push_back((now_ms, packet));
    }

    /// The oldest packet once it has waited longer than the active delay.
    pub fn pop(&mut self, now_ms: u64, reconnecting: bool) -> Option<TrackPacket> {
        let (at, _) = self.packets.front()?;
        let waited = now_ms.saturating_sub(*at);
        if self.preserve && reconnecting && waited <= self.limit_ms {
            self.active_ms = self.active_ms.max(waited);
            return None;
        }
        if waited > self.active_ms {
            return self.packets.pop_front().map(|(_, p)| p);
        }
        None
    }

    /// Milliseconds until the oldest packet is due, if any is held.
    pub fn due_in_ms(&self, now_ms: u64) -> Option<u64> {
        let (at, _) = self.packets.front()?;
        Some((at + self.active_ms + 1).saturating_sub(now_ms))
    }
}

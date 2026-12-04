use std::time::{Duration, Instant};

use rollive_setup::FrameRate;

/// Fixed-rate frame scheduler that never drifts: deadlines are whole frames of an exact fraction
/// counted from the start.
#[derive(Debug, Clone, Copy)]
pub struct FrameClock {
    rate: FrameRate,
    start: Instant,
    next: u64,
    rendered: u64,
    lagged: u64,
}

impl FrameClock {
    pub fn new(rate: FrameRate, start: Instant) -> Self {
        Self {
            rate: rate.sanitized(),
            start,
            next: 1,
            rendered: 0,
            lagged: 0,
        }
    }

    /// Time to wait from `now` until the next frame. When late, missed frames are skipped
    /// instead of rendered back to back, and counted as lagged.
    pub fn tick(&mut self, now: Instant) -> Duration {
        self.rendered += 1;
        let deadline = self.start + self.rate.frame_start(self.next);
        if deadline > now {
            self.next += 1;
            return deadline - now;
        }
        let due = self
            .rate
            .frames_in(now.saturating_duration_since(self.start));
        self.lagged += due - self.next;
        self.next = due + 1;
        Duration::ZERO
    }

    pub fn period(&self) -> Duration {
        self.rate.frame_start(1)
    }

    pub fn rate(&self) -> FrameRate {
        self.rate
    }

    /// Frames rendered so far.
    pub fn rendered(&self) -> u64 {
        self.rendered
    }

    /// Frames skipped because rendering fell behind.
    pub fn lagged(&self) -> u64 {
        self.lagged
    }
}

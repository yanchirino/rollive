use std::time::{Duration, Instant};

/// Buffered video past which a destination counts as congested.
const CONGESTED: Duration = Duration::from_millis(200);
/// Share of the current bitrate kept on each step down.
const LOWERED_PERCENT: u64 = 80;
/// Lowest share of the configured bitrate a stream goes down to.
const FLOOR_PERCENT: u64 = 30;
/// Share of the configured bitrate added on each step up.
const RAISE_PERCENT: u64 = 5;
const PERCENT: u64 = 100;
/// How long every queue must stay empty before each step up.
const CALM: Duration = Duration::from_secs(5);
/// Time a lower bitrate needs to show in the queues before the next step down.
const SETTLE: Duration = Duration::from_secs(1);

/// Follows the deepest destination queue of one stream: lowers the encoder bitrate while it
/// stays congested and wins it back in steps once every queue has been empty for a while.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitrateController {
    configured: u32,
    current: u32,
    lowered_at: Option<Instant>,
    empty_since: Option<Instant>,
}

impl BitrateController {
    pub fn new(configured_kbps: u32) -> Self {
        Self {
            configured: configured_kbps,
            current: configured_kbps,
            lowered_at: None,
            empty_since: None,
        }
    }

    pub fn current_kbps(&self) -> u32 {
        self.current
    }

    /// The bitrate to switch to given the video `buffered` in the deepest queue at `now`.
    pub fn update(&mut self, buffered: Duration, now: Instant) -> Option<u32> {
        if buffered > CONGESTED {
            self.empty_since = None;
            if self
                .lowered_at
                .is_some_and(|at| now.saturating_duration_since(at) < SETTLE)
            {
                return None;
            }
            let lowered = (self.share(self.current, LOWERED_PERCENT)).max(self.floor());
            let changed = self.change(lowered);
            if changed.is_some() {
                self.lowered_at = Some(now);
            }
            return changed;
        }
        if !buffered.is_zero() {
            self.empty_since = None;
            return None;
        }
        let since = *self.empty_since.get_or_insert(now);
        if now.saturating_duration_since(since) < CALM {
            return None;
        }
        self.empty_since = Some(now);
        let step = self.share(self.configured, RAISE_PERCENT).max(1);
        self.change(self.current.saturating_add(step).min(self.configured))
    }

    fn floor(&self) -> u32 {
        self.share(self.configured, FLOOR_PERCENT).max(1)
    }

    fn share(&self, kbps: u32, percent: u64) -> u32 {
        u32::try_from(u64::from(kbps) * percent / PERCENT).unwrap_or(self.configured)
    }

    fn change(&mut self, kbps: u32) -> Option<u32> {
        (kbps != self.current).then(|| {
            self.current = kbps;
            kbps
        })
    }
}

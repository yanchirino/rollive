use std::time::{Duration, Instant};

const FIRST_WAIT: Duration = Duration::from_millis(250);
const MAX_WAIT: Duration = Duration::from_secs(5);

/// When to try opening a device again: each failure doubles the wait, up to 5 s, so a missing
/// device is not probed every tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpenRetry {
    wait: Duration,
    next: Option<Instant>,
}

impl OpenRetry {
    pub fn due(&self, now: Instant) -> bool {
        self.next.is_none_or(|at| now >= at)
    }

    pub fn failed(&mut self, now: Instant) {
        self.wait = if self.wait.is_zero() {
            FIRST_WAIT
        } else {
            (self.wait * 2).min(MAX_WAIT)
        };
        self.next = Some(now + self.wait);
    }

    /// The wait after the last failure; zero before any.
    pub fn wait(&self) -> Duration {
        self.wait
    }
}

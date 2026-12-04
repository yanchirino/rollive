use std::time::Duration;

/// Shows the second field this much early, so a frame interval that is a hair short still does.
const TOLERANCE: Duration = Duration::from_millis(1);

/// Times the two fields of an interlaced source: each frame shows its first field when it
/// arrives and its second halfway to when the next one is expected.
#[derive(Debug, Clone, Copy, Default)]
pub struct FieldClock {
    arrived: Option<Duration>,
    half: Duration,
}

impl FieldClock {
    /// Notes a new frame arriving at clock time `now`.
    pub fn frame(&mut self, now: Duration) {
        if let Some(previous) = self.arrived {
            self.half = now.saturating_sub(previous) / 2;
        }
        self.arrived = Some(now);
    }

    pub fn second_field(&self, now: Duration) -> bool {
        self.arrived
            .is_some_and(|at| !self.half.is_zero() && now + TOLERANCE >= at + self.half)
    }
}

use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::CaptureError;

/// Lets screen captures through only while the system allows them. Captures are retried all the
/// time, and the system would show its prompt on each attempt, so it is asked once per launch.
#[derive(Debug, Default)]
pub struct ScreenAccess {
    asked: AtomicBool,
    denied: AtomicBool,
}

impl ScreenAccess {
    pub const fn new() -> Self {
        Self {
            asked: AtomicBool::new(false),
            denied: AtomicBool::new(false),
        }
    }

    pub fn check(
        &self,
        granted: impl FnOnce() -> bool,
        ask: impl FnOnce() -> bool,
    ) -> Result<(), CaptureError> {
        let allowed = granted() || (!self.asked.swap(true, Ordering::Relaxed) && ask());
        self.denied.store(!allowed, Ordering::Relaxed);
        if allowed {
            Ok(())
        } else {
            Err(CaptureError::ScreenDenied)
        }
    }

    pub fn denied(&self) -> bool {
        self.denied.load(Ordering::Relaxed)
    }
}

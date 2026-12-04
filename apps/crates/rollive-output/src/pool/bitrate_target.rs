use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// No change asked yet: the encoder keeps its configured bitrate.
const UNSET: u32 = 0;

/// The bitrate one dynamic video encoder should run at; its encoder picks a change up before
/// the next frame.
#[derive(Debug, Clone, Default)]
pub struct BitrateTarget(Arc<AtomicU32>);

impl BitrateTarget {
    pub fn set(&self, kbps: u32) {
        self.0.store(kbps.max(1), Ordering::Release);
    }

    /// The bitrate asked for, if any.
    pub fn requested(&self) -> Option<u32> {
        Some(self.0.load(Ordering::Acquire)).filter(|kbps| *kbps != UNSET)
    }
}

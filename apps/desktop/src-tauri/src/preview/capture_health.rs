use std::collections::HashMap;
use std::time::{Duration, Instant};

use rollive_capture::{CaptureFailure, VideoTarget};

/// A device that refused to open, or went away, is left alone this long before trying again.
const RETRY: Duration = Duration::from_secs(2);

/// Which captures may be (re)opened. Devices that fail to open or are unplugged are retried on
/// their own; a capture the system stopped stays stopped until the user restarts it.
#[derive(Debug, Default)]
pub struct CaptureHealth {
    waiting: HashMap<VideoTarget, Instant>,
    stopped: HashMap<VideoTarget, String>,
}

impl CaptureHealth {
    pub fn opening_failed(&mut self, target: VideoTarget, now: Instant) {
        self.waiting.insert(target, now);
    }

    pub fn report(&mut self, target: VideoTarget, failure: CaptureFailure, now: Instant) {
        match failure {
            CaptureFailure::Disconnected => self.opening_failed(target, now),
            CaptureFailure::Stopped(reason) => {
                self.stopped.insert(target, reason);
            }
        }
    }

    /// Lets the user's restart reopen a stopped capture right away.
    pub fn restart(&mut self, target: &VideoTarget) {
        self.stopped.remove(target);
        self.waiting.remove(target);
    }

    /// Drops what no source needs any more and retries whose delay has passed.
    pub fn retain(&mut self, wanted: impl Fn(&VideoTarget) -> bool, now: Instant) {
        self.waiting
            .retain(|target, at| wanted(target) && now.duration_since(*at) < RETRY);
        self.stopped.retain(|target, _| wanted(target));
    }

    pub fn may_open(&self, target: &VideoTarget) -> bool {
        !self.waiting.contains_key(target) && !self.stopped.contains_key(target)
    }

    pub fn is_stopped(&self, target: &VideoTarget) -> bool {
        self.stopped.contains_key(target)
    }
}

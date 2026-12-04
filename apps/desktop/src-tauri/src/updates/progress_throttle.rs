use std::time::{Duration, Instant};

use super::update_progress::UpdateProgress;

const INTERVAL: Duration = Duration::from_millis(100);

/// Adds downloaded chunks up and lets through at most one progress report per `INTERVAL`, plus
/// the final one.
#[derive(Debug, Default)]
pub struct ProgressThrottle {
    downloaded: u64,
    last: Option<Instant>,
}

impl ProgressThrottle {
    pub fn chunk(
        &mut self,
        bytes: usize,
        total: Option<u64>,
        now: Instant,
    ) -> Option<UpdateProgress> {
        self.downloaded += u64::try_from(bytes).unwrap_or(u64::MAX);
        let done = total.is_some_and(|total| self.downloaded >= total);
        let due = self
            .last
            .is_none_or(|last| now.duration_since(last) >= INTERVAL);
        (done || due).then(|| {
            self.last = Some(now);
            UpdateProgress {
                downloaded: self.downloaded,
                total,
            }
        })
    }
}

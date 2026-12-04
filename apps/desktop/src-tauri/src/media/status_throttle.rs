use std::time::{Duration, Instant};

use rollive_scene::MediaStatus;

/// A playing position is published this often; anything else as soon as it changes.
const POSITION_INTERVAL: Duration = Duration::from_millis(250);

/// Decides when the playback statuses are worth publishing.
#[derive(Debug, Default)]
pub struct StatusThrottle {
    last: Vec<MediaStatus>,
    published: Option<Instant>,
}

impl StatusThrottle {
    /// `statuses` when they should be published at `now`.
    pub fn changed(
        &mut self,
        mut statuses: Vec<MediaStatus>,
        now: Instant,
    ) -> Option<Vec<MediaStatus>> {
        statuses.sort_by_key(|s| s.source.0);
        let moved_only = statuses.len() == self.last.len()
            && statuses.iter().zip(&self.last).all(|(new, old)| {
                MediaStatus {
                    position_ms: old.position_ms,
                    ..*new
                } == *old
            });
        if statuses == self.last {
            return None;
        }
        let due = self
            .published
            .is_none_or(|at| now.saturating_duration_since(at) >= POSITION_INTERVAL);
        if moved_only && !due {
            return None;
        }
        self.last.clone_from(&statuses);
        self.published = Some(now);
        Some(statuses)
    }
}

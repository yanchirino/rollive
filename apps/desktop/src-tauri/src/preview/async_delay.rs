use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use rollive_media::VideoFrame;
use rollive_scene::SourceId;

/// Frames of live sources held in memory, before upload, for their async delay.
#[derive(Debug, Default)]
pub struct AsyncDelay {
    queues: HashMap<SourceId, VecDeque<(Duration, Arc<VideoFrame>)>>,
}

impl AsyncDelay {
    /// Queues `frame`, which arrived at `now`, and returns the newest frame at least `ms` old,
    /// or `None` while nothing is old enough. Without a delay the frame passes straight through;
    /// a held frame lets go of its capture surface so the capture keeps delivering.
    pub fn delay(
        &mut self,
        source: SourceId,
        frame: Arc<VideoFrame>,
        ms: u32,
        now: Duration,
    ) -> Option<Arc<VideoFrame>> {
        if ms == 0 {
            self.queues.remove(&source);
            return Some(frame);
        }
        let held = if frame.holds_surface() {
            Arc::new(frame.detached()?)
        } else {
            frame
        };
        let queue = self.queues.entry(source).or_default();
        queue.push_back((now, held));
        let due = now.checked_sub(Duration::from_millis(u64::from(ms)))?;
        let mut shown = None;
        while queue.front().is_some_and(|(at, _)| *at <= due) {
            shown = queue.pop_front().map(|(_, frame)| frame);
        }
        shown
    }

    /// Drops the queues of sources `keep` rejects.
    pub fn retain(&mut self, keep: impl Fn(SourceId) -> bool) {
        self.queues.retain(|id, _| keep(*id));
    }
}

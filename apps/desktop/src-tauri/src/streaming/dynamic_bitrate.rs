use std::time::{Duration, Instant};

use rollive_output::{BitrateController, BitrateTarget, LinkState, LinkStatus};

/// The stream's own encoder bitrate following its live destinations' queues.
#[derive(Debug)]
pub struct DynamicBitrate {
    target: BitrateTarget,
    controller: BitrateController,
}

impl DynamicBitrate {
    pub fn new(target: BitrateTarget, configured_kbps: u32) -> Self {
        Self {
            target,
            controller: BitrateController::new(configured_kbps),
        }
    }

    pub fn follow(&mut self, links: &[LinkStatus]) {
        let deepest = links
            .iter()
            .filter(|link| link.state == LinkState::Live)
            .map(|link| link.buffered_ms)
            .max();
        let Some(deepest) = deepest else {
            return;
        };
        let buffered = Duration::from_millis(u64::from(deepest));
        if let Some(kbps) = self.controller.update(buffered, Instant::now()) {
            self.target.set(kbps);
        }
    }
}

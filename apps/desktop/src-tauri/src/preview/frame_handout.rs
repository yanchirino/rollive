use std::collections::HashMap;
use std::sync::Arc;

use rollive_media::VideoFrame;
use rollive_scene::SourceId;

/// Hands a device's newest frame to the sources that want it now and keeps it for the others,
/// so a source shown again starts from the newest frame its device delivered.
#[derive(Debug, Default)]
pub struct FrameHandout {
    missed: HashMap<SourceId, Arc<VideoFrame>>,
}

impl FrameHandout {
    pub fn hand_out(
        &mut self,
        sources: &[SourceId],
        latest: Option<&Arc<VideoFrame>>,
        wanted: &impl Fn(SourceId) -> bool,
    ) -> Vec<(SourceId, Arc<VideoFrame>)> {
        let mut frames = Vec::new();
        for id in sources {
            if !wanted(*id) {
                if let Some(frame) = latest {
                    self.missed.insert(*id, Arc::clone(frame));
                }
                continue;
            }
            let missed = self.missed.remove(id);
            if let Some(frame) = latest.cloned().or(missed) {
                frames.push((*id, frame));
            }
        }
        frames
    }

    pub fn retain(&mut self, alive: impl Fn(SourceId) -> bool) {
        self.missed.retain(|id, _| alive(*id));
    }
}

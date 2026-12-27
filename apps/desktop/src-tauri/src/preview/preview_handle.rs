use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rollive_capture::AudioBuffer;
use rollive_render::Canvas;
use rollive_scene::SourceId;

use super::layout::PreviewLayout;
use super::render_stats::RenderStats;
use super::source_size::SourceSize;
use super::transition_handle::TransitionHandle;
use crate::shared::lock;

#[derive(Debug, Default)]
struct Shared {
    layout: PreviewLayout,
    size: (u32, u32),
    render: RenderStats,
    source_sizes: HashMap<SourceId, (u32, u32)>,
    restarts: Vec<SourceId>,
    stopped: Vec<SourceId>,
    screen_denied: bool,
    capture_audio: HashMap<SourceId, AudioBuffer>,
    preview_disabled: bool,
}

/// Lets commands and window events steer the render thread, and read back its numbers.
#[derive(Debug, Clone, Default)]
pub struct PreviewHandle {
    shared: Arc<Mutex<Shared>>,
    transition: TransitionHandle,
}

impl PreviewHandle {
    pub fn transition(&self) -> &TransitionHandle {
        &self.transition
    }

    pub fn set_layout(&self, layout: PreviewLayout) {
        lock(&self.shared).layout = layout;
    }

    pub fn resize(&self, size: (u32, u32)) {
        lock(&self.shared).size = size;
    }

    /// What the main window paints and its size; a disabled preview is left out.
    pub fn snapshot(&self) -> (PreviewLayout, (u32, u32)) {
        let shared = lock(&self.shared);
        let layout = if shared.preview_disabled {
            shared.layout.without(Canvas::Preview)
        } else {
            shared.layout.clone()
        };
        (layout, shared.size)
    }

    /// Turns the main window's preview on or off; projectors keep showing it.
    pub fn set_preview_enabled(&self, enabled: bool) {
        lock(&self.shared).preview_disabled = !enabled;
    }

    pub fn preview_enabled(&self) -> bool {
        !lock(&self.shared).preview_disabled
    }

    pub fn set_render_stats(&self, stats: RenderStats) {
        lock(&self.shared).render = stats;
    }

    pub fn render_stats(&self) -> RenderStats {
        lock(&self.shared).render
    }

    /// Stores the sizes sources arrive at; true when they differ from the last ones.
    pub fn set_source_sizes(
        &self,
        sizes: impl IntoIterator<Item = (SourceId, (u32, u32))>,
    ) -> bool {
        let sizes: HashMap<_, _> = sizes.into_iter().collect();
        let mut shared = lock(&self.shared);
        let changed = shared.source_sizes != sizes;
        shared.source_sizes = sizes;
        changed
    }

    /// Every source that has delivered a frame, with its pixel size.
    pub fn source_sizes(&self) -> Vec<SourceSize> {
        lock(&self.shared)
            .source_sizes
            .iter()
            .map(|(source, (width, height))| SourceSize {
                source: *source,
                width: *width,
                height: *height,
            })
            .collect()
    }

    /// Asks the render thread to reopen the capture behind `source`.
    pub fn request_restart(&self, source: SourceId) {
        lock(&self.shared).restarts.push(source);
    }

    pub fn take_restarts(&self) -> Vec<SourceId> {
        std::mem::take(&mut lock(&self.shared).restarts)
    }

    /// Records the sources whose capture stopped; true when that list changed.
    pub fn set_stopped(&self, stopped: Vec<SourceId>) -> bool {
        let mut shared = lock(&self.shared);
        let changed = shared.stopped != stopped;
        shared.stopped = stopped;
        changed
    }

    pub fn stopped(&self) -> Vec<SourceId> {
        lock(&self.shared).stopped.clone()
    }

    /// Records whether the system refuses screen captures; true when that changed.
    pub fn set_screen_denied(&self, denied: bool) -> bool {
        std::mem::replace(&mut lock(&self.shared).screen_denied, denied) != denied
    }

    pub fn screen_denied(&self) -> bool {
        lock(&self.shared).screen_denied
    }

    /// Publishes the sound each capture carries, for the audio engine to mix; true when the set
    /// of sources with sound changed.
    pub fn set_capture_audio(&self, buffers: Vec<(SourceId, AudioBuffer)>) -> bool {
        let mut shared = lock(&self.shared);
        let before: Vec<SourceId> = sorted_keys(&shared.capture_audio);
        shared.capture_audio = buffers.into_iter().collect();
        before != sorted_keys(&shared.capture_audio)
    }

    /// Sources whose capture carries sound.
    pub fn capture_audio_sources(&self) -> Vec<SourceId> {
        sorted_keys(&lock(&self.shared).capture_audio)
    }

    pub fn capture_audio(&self, source: SourceId) -> Option<AudioBuffer> {
        lock(&self.shared).capture_audio.get(&source).cloned()
    }
}

fn sorted_keys(map: &HashMap<SourceId, AudioBuffer>) -> Vec<SourceId> {
    let mut keys: Vec<SourceId> = map.keys().copied().collect();
    keys.sort_by_key(|id| id.0);
    keys
}

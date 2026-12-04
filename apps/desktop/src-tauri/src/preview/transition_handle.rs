use std::sync::{Arc, Mutex};

use rollive_scene::TransitionId;

use crate::shared::lock;
use crate::transition::{TransitionAudio, TransitionRequest};

#[derive(Debug, Default)]
struct Shared {
    transitioning: bool,
    request: Option<TransitionRequest>,
    manual: Option<f32>,
    transition_audio: Option<TransitionAudio>,
    stinger_audio: Vec<f32>,
    unreadable: Vec<TransitionId>,
}

/// What commands and the render thread tell each other about scene transitions.
#[derive(Debug, Clone, Default)]
pub struct TransitionHandle {
    shared: Arc<Mutex<Shared>>,
}

impl TransitionHandle {
    /// Records whether a scene transition is running; true when that changed.
    pub fn set_transitioning(&self, transitioning: bool) -> bool {
        let mut shared = lock(&self.shared);
        let changed = shared.transitioning != transitioning;
        shared.transitioning = transitioning;
        changed
    }

    pub fn transitioning(&self) -> bool {
        lock(&self.shared).transitioning
    }

    /// How the next program change plays; set while the setup is locked, before the change.
    pub fn request_transition(&self, request: TransitionRequest) {
        lock(&self.shared).request = Some(request);
    }

    pub fn take_request(&self) -> Option<TransitionRequest> {
        lock(&self.shared).request.take()
    }

    /// Where the T-bar holds the manual transition; `None` once it let go.
    pub fn set_manual(&self, t: Option<f32>) {
        lock(&self.shared).manual = t;
    }

    pub fn manual(&self) -> Option<f32> {
        lock(&self.shared).manual
    }

    pub fn set_transition_audio(&self, audio: Option<TransitionAudio>) {
        lock(&self.shared).transition_audio = audio;
    }

    pub fn transition_audio(&self) -> Option<TransitionAudio> {
        lock(&self.shared).transition_audio
    }

    /// Queues the stinger's sound for the mixer.
    pub fn push_stinger_audio(&self, samples: &[f32]) {
        lock(&self.shared).stinger_audio.extend_from_slice(samples);
    }

    pub fn take_stinger_audio(&self) -> Vec<f32> {
        std::mem::take(&mut lock(&self.shared).stinger_audio)
    }

    /// Records the stingers that cannot be read; true when that list changed.
    pub fn set_unreadable(&self, mut ids: Vec<TransitionId>) -> bool {
        ids.sort_by_key(|id| id.0);
        ids.dedup();
        let mut shared = lock(&self.shared);
        let changed = shared.unreadable != ids;
        shared.unreadable = ids;
        changed
    }

    /// Adds one stinger found unreadable while switching; true when it was not known.
    pub fn mark_unreadable(&self, id: TransitionId) -> bool {
        let mut ids = self.unreadable();
        ids.push(id);
        self.set_unreadable(ids)
    }

    pub fn unreadable(&self) -> Vec<TransitionId> {
        lock(&self.shared).unreadable.clone()
    }
}

use std::collections::HashMap;
use std::sync::Arc;

use rollive_scene::{SceneCollection, SourceId};

use crate::setup::Setup;
use crate::source_audio::SourceAudio;

/// The undoable part of a setup: scenes, sources with their filters and settings, and each
/// source's mixer settings. Parts equal to the previous snapshot's are shared, not copied.
#[derive(Debug, Clone, PartialEq)]
pub struct SetupSnapshot {
    pub scenes: Arc<SceneCollection>,
    pub audio: Arc<HashMap<SourceId, SourceAudio>>,
}

impl SetupSnapshot {
    pub fn capture(setup: &Setup, previous: Option<&Self>) -> Self {
        let scenes = match previous {
            Some(p) if *p.scenes == setup.scenes => p.scenes.clone(),
            _ => Arc::new(setup.scenes.clone()),
        };
        let audio = match previous {
            Some(p) if *p.audio == setup.audio.sources => p.audio.clone(),
            _ => Arc::new(setup.audio.sources.clone()),
        };
        Self { scenes, audio }
    }

    /// Puts the snapshot back into `setup`.
    pub fn restore(&self, setup: &mut Setup) {
        setup.scenes = (*self.scenes).clone();
        setup.audio.sources.clone_from(&self.audio);
    }
}

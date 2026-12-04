use rollive_scene::{Monitoring, SceneId, SourceId};

/// What the mixer needs from a running transition: both scenes with their gains and the
/// stinger's own sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransitionAudio {
    pub from: Option<SceneId>,
    pub to: Option<SceneId>,
    pub gains: (f32, f32),
    pub stinger: Option<(SourceId, Monitoring)>,
}

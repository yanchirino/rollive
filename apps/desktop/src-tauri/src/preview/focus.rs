use rollive_scene::{SceneId, SourceId};

/// What a dialog previews in the focus canvas: one source, or a whole scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Source(SourceId),
    Scene(SceneId),
}

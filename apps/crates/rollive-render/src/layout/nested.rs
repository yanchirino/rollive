use rollive_scene::{SceneId, SourceId};

/// A scene or group drawn into its own texture first, which `source`'s items then show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nested {
    pub source: SourceId,
    pub scene: SceneId,
    pub size: (u32, u32),
}

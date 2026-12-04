use rollive_scene::{SceneId, SceneKind};
use rollive_setup::Setup;

/// The scenes the multiview counts, without groups.
pub fn listed_scenes(setup: &Setup) -> Vec<SceneId> {
    setup
        .scenes
        .scenes
        .iter()
        .filter(|s| s.kind == SceneKind::Scene)
        .map(|s| s.id)
        .collect()
}

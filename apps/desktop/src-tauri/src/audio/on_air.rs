use rollive_scene::{SceneId, SourceId};
use rollive_setup::Setup;

use crate::transition::TransitionAudio;

/// The sources heard and the gain each is heard at: the program scene's at full gain, or, during
/// a transition, both scenes' at their transition gains, summed for a source in both. A black
/// program is silent.
pub fn on_air(setup: &Setup, transition: Option<&TransitionAudio>) -> Vec<(SourceId, f32)> {
    let scenes = match transition {
        Some(t) => vec![(t.from, t.gains.0), (t.to, t.gains.1)],
        None => vec![(setup.scenes.on_air(), 1.0)],
    };
    let mut heard: Vec<(SourceId, f32)> = Vec::new();
    for (scene, gain) in scenes {
        for source in sources_of(setup, scene) {
            match heard.iter_mut().find(|(id, _)| *id == source) {
                Some((_, kept)) => *kept += gain,
                None => heard.push((source, gain)),
            }
        }
    }
    heard
}

fn sources_of(setup: &Setup, scene: Option<SceneId>) -> Vec<SourceId> {
    let Some(scene) = scene.and_then(|id| setup.scenes.scene(id).ok()) else {
        return Vec::new();
    };
    let mut ids: Vec<SourceId> = scene.items.iter().map(|item| item.source).collect();
    ids.dedup();
    ids.retain(|id| setup.scenes.sources.iter().any(|s| s.id == *id));
    ids
}

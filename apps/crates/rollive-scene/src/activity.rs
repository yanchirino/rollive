use std::collections::HashSet;

use crate::collection::SceneCollection;
use crate::scene_id::SceneId;
use crate::source_id::SourceId;

/// Which sources are active (visible on air on either canvas, through nested scenes and groups
/// too) and which are showing (visible on air or in a preview).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activity {
    active: HashSet<SourceId>,
    showing: HashSet<SourceId>,
}

impl Activity {
    pub fn of(scenes: &SceneCollection) -> Self {
        let mut active = HashSet::new();
        visit(scenes, scenes.program, &mut active, &mut Vec::new());
        if let Some(vertical) = &scenes.vertical {
            visit(scenes, vertical.program, &mut active, &mut Vec::new());
        }
        let mut showing = active.clone();
        let cued = scenes.vertical.and_then(|v| v.preview);
        for preview in scenes.preview.into_iter().chain(cued) {
            visit(scenes, preview, &mut showing, &mut Vec::new());
        }
        Self { active, showing }
    }

    pub fn is_active(&self, source: SourceId) -> bool {
        self.active.contains(&source)
    }

    pub fn is_showing(&self, source: SourceId) -> bool {
        self.showing.contains(&source)
    }
}

fn visit(
    scenes: &SceneCollection,
    scene: SceneId,
    found: &mut HashSet<SourceId>,
    path: &mut Vec<SceneId>,
) {
    if path.contains(&scene) {
        return;
    }
    let Ok(composed) = scenes.composed_scene(scene) else {
        return;
    };
    path.push(scene);
    for item in composed.items.iter().filter(|item| item.visible) {
        found.insert(item.source);
        if let Some(nested) = scenes
            .source(item.source)
            .ok()
            .and_then(|s| s.kind.nested_scene())
        {
            visit(scenes, nested, found, path);
        }
    }
    path.pop();
}

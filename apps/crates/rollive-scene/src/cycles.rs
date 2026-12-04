use crate::collection::SceneCollection;
use crate::error::{Result, SceneError};
use crate::scene_id::SceneId;
use crate::scene_item_id::SceneItemId;
use crate::source_kind::SourceKind;

impl SceneCollection {
    /// Refuses a source of `kind` in `scene` when it would make the scene contain itself.
    pub(crate) fn check_nesting(&self, scene: SceneId, kind: &SourceKind) -> Result<()> {
        match kind.nested_scene() {
            Some(nested) if self.would_cycle(scene, nested) => Err(SceneError::Cycle),
            _ => Ok(()),
        }
    }

    /// Whether showing `child` inside `parent` would make a scene contain itself, directly or
    /// through other scenes and groups.
    pub fn would_cycle(&self, parent: SceneId, child: SceneId) -> bool {
        let mut stack = vec![child];
        let mut seen = Vec::new();
        while let Some(scene) = stack.pop() {
            if scene == parent {
                return true;
            }
            if seen.contains(&scene) {
                continue;
            }
            seen.push(scene);
            stack.extend(self.children(scene));
        }
        false
    }

    /// Scenes and groups shown by `scene`'s items.
    pub fn children(&self, scene: SceneId) -> Vec<SceneId> {
        self.scene(scene).map_or_else(
            |_| Vec::new(),
            |s| {
                s.items
                    .iter()
                    .filter_map(|i| self.source(i.source).ok()?.kind.nested_scene())
                    .collect()
            },
        )
    }

    /// Removes every item that closes a cycle, as a loaded setup may hold.
    pub fn drop_cycles(&mut self) {
        while let Some((scene, item)) = self.first_cycle() {
            if let Ok(scene) = self.scene_mut(scene) {
                scene.items.retain(|i| i.id != item);
            }
        }
    }

    fn first_cycle(&self) -> Option<(SceneId, SceneItemId)> {
        self.scenes.iter().find_map(|scene| {
            scene.items.iter().find_map(|item| {
                let nested = self.source(item.source).ok()?.kind.nested_scene()?;
                self.would_cycle(scene.id, nested)
                    .then_some((scene.id, item.id))
            })
        })
    }
}

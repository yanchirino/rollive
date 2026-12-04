use serde::{Deserialize, Serialize};

use crate::error::{Result, SceneError};
use crate::filter_id::FilterId;
use crate::placed_item::PlacedItem;
use crate::scene::Scene;
use crate::scene_id::SceneId;
use crate::scene_item::SceneItem;
use crate::scene_item_id::SceneItemId;
use crate::scene_kind::SceneKind;
use crate::source::Source;
use crate::source_id::SourceId;
use crate::source_kind::SourceKind;
use crate::transform::Transform;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SceneCollection {
    pub sources: Vec<Source>,
    /// Scenes and the groups they hold, in the order the scene list shows them.
    pub scenes: Vec<Scene>,
    pub program: SceneId,
    pub preview: Option<SceneId>,
    /// Private copy of the scene on air in studio mode, so editing the preview never changes
    /// the program; never saved.
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub program_snapshot: Option<Scene>,
    /// Sources copied for `program_snapshot`; never saved.
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub snapshot_sources: Vec<Source>,
    /// The program shows black, after a fade to black, until the next switch; never saved.
    #[serde(skip)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub black: bool,
}

impl SceneCollection {
    pub fn new(first_scene: &str) -> Self {
        let scene = Scene::new(first_scene, SceneKind::Scene);
        Self {
            program: scene.id,
            preview: None,
            sources: Vec::new(),
            scenes: vec![scene],
            program_snapshot: None,
            snapshot_sources: Vec::new(),
            black: false,
        }
    }

    pub fn scene(&self, id: SceneId) -> Result<&Scene> {
        self.scenes
            .iter()
            .find(|s| s.id == id)
            .ok_or(SceneError::SceneNotFound)
    }

    pub(crate) fn scene_mut(&mut self, id: SceneId) -> Result<&mut Scene> {
        self.scenes
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(SceneError::SceneNotFound)
    }

    pub fn source(&self, id: SourceId) -> Result<&Source> {
        self.all_sources()
            .find(|s| s.id == id)
            .ok_or(SceneError::SourceNotFound)
    }

    pub(crate) fn source_mut(&mut self, id: SourceId) -> Result<&mut Source> {
        self.sources
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(SceneError::SourceNotFound)
    }

    /// Every source to render: the saved ones plus the program snapshot's copies.
    pub fn all_sources(&self) -> impl Iterator<Item = &Source> {
        self.sources.iter().chain(&self.snapshot_sources)
    }

    /// What to draw for `id`: the program snapshot when `id` is on air and has one.
    pub fn composed_scene(&self, id: SceneId) -> Result<&Scene> {
        match &self.program_snapshot {
            Some(snapshot) if id == self.program => Ok(snapshot),
            _ => self.scene(id),
        }
    }

    pub fn item(&self, scene: SceneId, item: SceneItemId) -> Result<&SceneItem> {
        self.scene(scene)?
            .items
            .iter()
            .find(|i| i.id == item)
            .ok_or(SceneError::ItemNotFound)
    }

    pub(crate) fn item_mut(&mut self, scene: SceneId, item: SceneItemId) -> Result<&mut SceneItem> {
        self.scene_mut(scene)?
            .items
            .iter_mut()
            .find(|i| i.id == item)
            .ok_or(SceneError::ItemNotFound)
    }

    /// Changes one item in place.
    pub fn edit_item(
        &mut self,
        scene: SceneId,
        item: SceneItemId,
        edit: impl FnOnce(&mut SceneItem),
    ) -> Result<()> {
        edit(self.item_mut(scene, item)?);
        Ok(())
    }

    /// Adds a scene after the last one; group scenes stay at the end of the list.
    pub fn add_scene(&mut self, name: &str) -> SceneId {
        let scene = Scene::new(name, SceneKind::Scene);
        let id = scene.id;
        let at = self
            .scenes
            .iter()
            .position(|s| s.kind == SceneKind::Group)
            .unwrap_or(self.scenes.len());
        self.scenes.insert(at, scene);
        id
    }

    /// A new scene holding its own copies of the placed sources; nothing changes if a source is
    /// missing.
    pub fn add_scene_with(&mut self, name: &str, items: &[PlacedItem]) -> Result<()> {
        for item in items {
            self.source(item.source)?;
        }
        let mut placed = Vec::with_capacity(items.len());
        for item in items {
            placed.push(SceneItem::new(
                self.copy_source(item.source)?,
                item.transform,
            ));
        }
        let id = self.add_scene(name);
        self.scene_mut(id)?.items = placed;
        Ok(())
    }

    /// Duplicates a source with its settings and filters under new ids, so editing one never
    /// changes the other. A group gets its own group scene, whose items still share their
    /// sources.
    pub(crate) fn copy_source(&mut self, id: SourceId) -> Result<SourceId> {
        let mut copy = self.source(id)?.clone();
        copy.id = SourceId::new();
        for filter in &mut copy.filters {
            filter.id = FilterId::new();
        }
        if let SourceKind::Group { scene, .. } = &mut copy.kind {
            let mut group = self.scene(*scene)?.clone();
            group.id = SceneId::new();
            for item in &mut group.items {
                item.id = SceneItemId::new();
            }
            *scene = group.id;
            self.scenes.push(group);
        }
        let new_id = copy.id;
        self.sources.push(copy);
        Ok(new_id)
    }

    /// Puts `source` itself in `scene` at its native size, so edits to the source show
    /// everywhere it is used.
    pub fn add_reference(&mut self, scene: SceneId, source: SourceId) -> Result<SceneItemId> {
        self.scene(scene)?;
        self.check_nesting(scene, &self.source(source)?.kind)?;
        self.place(scene, source)
    }

    fn place(&mut self, scene: SceneId, source: SourceId) -> Result<SceneItemId> {
        let is_group = matches!(self.source(source)?.kind, SourceKind::Group { .. });
        let items = &mut self.scene_mut(scene)?.items;
        if is_group && items.iter().any(|i| i.source == source) {
            return Err(SceneError::GroupAlreadyInScene);
        }
        let item = SceneItem::new(source, Transform::native());
        let id = item.id;
        items.push(item);
        Ok(id)
    }

    /// Places an independent copy of `item`'s source in `into`, with the item's transform and
    /// compositing.
    pub fn duplicate(
        &mut self,
        scene: SceneId,
        item: SceneItemId,
        into: SceneId,
    ) -> Result<SceneItemId> {
        let original = self.item(scene, item)?.clone();
        self.scene(into)?;
        let source = self.copy_source(original.source)?;
        let copy = SceneItem {
            id: SceneItemId::new(),
            source,
            ..original
        };
        let id = copy.id;
        self.scene_mut(into)?.items.push(copy);
        Ok(id)
    }

    pub fn rename_scene(&mut self, id: SceneId, name: &str) -> Result<()> {
        self.scene_mut(id)?.name = name.into();
        Ok(())
    }

    pub fn remove_scene(&mut self, id: SceneId) -> Result<()> {
        let scenes = self
            .scenes
            .iter()
            .filter(|s| s.kind == SceneKind::Scene)
            .count();
        if self.scene(id)?.kind == SceneKind::Scene && scenes == 1 {
            return Err(SceneError::LastScene);
        }
        self.scenes.retain(|s| s.id != id);
        self.sources.retain(|s| s.kind.nested_scene() != Some(id));
        self.drop_orphan_items();
        if self.program == id
            && let Some(first) = self.scenes.iter().find(|s| s.kind == SceneKind::Scene)
        {
            self.program = first.id;
        }
        if self.preview == Some(id) {
            self.preview = None;
        }
        Ok(())
    }

    pub fn move_scene(&mut self, from: usize, to: usize) -> Result<()> {
        move_in(&mut self.scenes, from, to)
    }

    fn switchable(&self, id: SceneId) -> Result<()> {
        match self.scene(id)?.kind {
            SceneKind::Scene => Ok(()),
            SceneKind::Group => Err(SceneError::SceneNotFound),
        }
    }

    pub fn set_program(&mut self, id: SceneId) -> Result<()> {
        self.switchable(id)?;
        self.program = id;
        self.black = false;
        Ok(())
    }

    /// What the program shows: its scene, or nothing while it is black.
    pub fn on_air(&self) -> Option<SceneId> {
        (!self.black).then_some(self.program)
    }

    pub fn set_preview(&mut self, id: Option<SceneId>) -> Result<()> {
        if let Some(id) = id {
            self.switchable(id)?;
        }
        self.preview = id;
        Ok(())
    }

    /// Creates a source and places it on top of `scene` at its native size.
    pub fn add_source(&mut self, scene: SceneId, name: &str, kind: SourceKind) -> Result<SourceId> {
        self.scene(scene)?;
        self.check_nesting(scene, &kind)?;
        let source = Source::new(name, kind.sanitized());
        let id = source.id;
        self.sources.push(source);
        self.place(scene, id)?;
        Ok(id)
    }

    pub fn rename_source(&mut self, id: SourceId, name: &str) -> Result<()> {
        let source = self.source_mut(id)?;
        source.name = name.into();
        if let SourceKind::RemoteGuest { follows_guest, .. } = &mut source.kind {
            *follows_guest = false;
        }
        Ok(())
    }

    /// Names the sources of guest slot `slot` that follow their guest after `name`; returns
    /// whether any changed.
    pub fn name_guest_sources(&mut self, slot: u8, name: &str) -> bool {
        let mut changed = false;
        for source in &mut self.sources {
            let follows = matches!(
                source.kind,
                SourceKind::RemoteGuest { slot: s, follows_guest: true } if s == slot
            );
            if follows && source.name != name {
                source.name = name.into();
                changed = true;
            }
        }
        changed
    }

    /// Changes a source's settings; refused when it would make a scene contain itself.
    pub fn update_source(&mut self, id: SourceId, kind: SourceKind) -> Result<()> {
        self.source_mut(id)?;
        let parents = self
            .scenes
            .iter()
            .filter(|s| s.items.iter().any(|i| i.source == id));
        for parent in parents {
            self.check_nesting(parent.id, &kind)?;
        }
        let source = self.source_mut(id)?;
        let mut kind = kind.sanitized();
        // A hand-given name survives edits to the guest source's other settings.
        if let (
            SourceKind::RemoteGuest { follows_guest, .. },
            SourceKind::RemoteGuest {
                follows_guest: false,
                ..
            },
        ) = (&mut kind, &source.kind)
        {
            *follows_guest = false;
        }
        source.kind = kind;
        Ok(())
    }

    /// Removes the source and every item referencing it in all scenes.
    pub fn remove_source(&mut self, id: SourceId) -> Result<()> {
        self.source(id)?;
        self.sources.retain(|s| s.id != id);
        self.drop_orphan_items();
        Ok(())
    }

    /// Takes the item out of its scene only; its source goes once no item uses it.
    pub fn remove_item(&mut self, scene: SceneId, item: SceneItemId) -> Result<()> {
        let items = &mut self.scene_mut(scene)?.items;
        let index = items
            .iter()
            .position(|i| i.id == item)
            .ok_or(SceneError::ItemNotFound)?;
        let removed = items.remove(index).source;
        let used = self
            .scenes
            .iter()
            .any(|scene| scene.items.iter().any(|item| item.source == removed));
        if !used {
            self.sources.retain(|source| source.id != removed);
            self.drop_orphan_items();
        }
        Ok(())
    }

    pub fn move_item(&mut self, scene: SceneId, item: SceneItemId, to: usize) -> Result<()> {
        let scene = self.scene_mut(scene)?;
        let from = scene.position(item).ok_or(SceneError::ItemNotFound)?;
        move_in(&mut scene.items, from, to)
    }

    pub fn set_transform(
        &mut self,
        scene: SceneId,
        item: SceneItemId,
        transform: Transform,
    ) -> Result<()> {
        self.edit_item(scene, item, |i| i.transform = transform)
    }

    /// Sets several items' transforms at once; nothing changes if one is missing.
    pub fn set_transforms(
        &mut self,
        scene: SceneId,
        transforms: &[(SceneItemId, Transform)],
    ) -> Result<()> {
        for (item, _) in transforms {
            self.item(scene, *item)?;
        }
        for (item, transform) in transforms {
            self.set_transform(scene, *item, *transform)?;
        }
        Ok(())
    }

    /// Drops items whose source is gone, and group scenes no source shows any more together
    /// with the sources only they used.
    pub(crate) fn drop_orphan_items(&mut self) {
        loop {
            let alive: Vec<SourceId> = self.sources.iter().map(|s| s.id).collect();
            for scene in &mut self.scenes {
                scene.items.retain(|item| alive.contains(&item.source));
            }
            let shown: Vec<SceneId> = self
                .sources
                .iter()
                .filter_map(|s| s.kind.nested_scene())
                .collect();
            let (dropped, kept): (Vec<Scene>, Vec<Scene>) = std::mem::take(&mut self.scenes)
                .into_iter()
                .partition(|s| s.kind == SceneKind::Group && !shown.contains(&s.id));
            self.scenes = kept;
            let used: Vec<SourceId> = self
                .scenes
                .iter()
                .flat_map(|s| s.items.iter().map(|i| i.source))
                .collect();
            let before = self.sources.len();
            self.sources.retain(|s| {
                let held = dropped
                    .iter()
                    .any(|g| g.items.iter().any(|i| i.source == s.id));
                let unused_group = matches!(s.kind, SourceKind::Group { .. });
                used.contains(&s.id) || !(held || unused_group)
            });
            if dropped.is_empty() && before == self.sources.len() {
                return;
            }
        }
    }
}

pub(crate) fn move_in<T>(list: &mut Vec<T>, from: usize, to: usize) -> Result<()> {
    if from >= list.len() || to >= list.len() {
        return Err(SceneError::IndexOutOfRange);
    }
    let value = list.remove(from);
    list.insert(to, value);
    Ok(())
}

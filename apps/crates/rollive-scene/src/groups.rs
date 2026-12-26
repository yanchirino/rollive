#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "group extents are canvas pixels, far below 2^24 and positive"
)]

use crate::affine::Affine;
use crate::align::Align;
use crate::bounds::Bounds;
use crate::collection::SceneCollection;
use crate::error::{Result, SceneError};
use crate::item_matrix::item_matrix;
use crate::scene::Scene;
use crate::scene_id::SceneId;
use crate::scene_item::SceneItem;
use crate::scene_item_id::SceneItemId;
use crate::scene_kind::SceneKind;
use crate::source::Source;
use crate::source_kind::SourceKind;
use crate::source_size::SourceSize;
use crate::transform::Transform;

const UNIT_CORNERS: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

impl SceneCollection {
    /// Moves `items` of `scene` into a new group placed where the topmost of them was, keeping
    /// where each one shows; `sizes` lets items without a box measure themselves.
    pub fn group_items(
        &mut self,
        scene: SceneId,
        items: &[SceneItemId],
        name: &str,
        sizes: &[SourceSize],
    ) -> Result<SceneItemId> {
        if items.is_empty() {
            return Err(SceneError::EmptyGroup);
        }
        let parent = self.scene(scene)?;
        let mut picked = Vec::with_capacity(items.len());
        for id in items {
            let item = parent
                .items
                .iter()
                .find(|i| i.id == *id)
                .ok_or(SceneError::ItemNotFound)?;
            if matches!(self.source(item.source)?.kind, SourceKind::Group { .. }) {
                return Err(SceneError::NestedGroup);
            }
            picked.push(item.id);
        }
        let top = parent
            .items
            .iter()
            .rposition(|i| picked.contains(&i.id))
            .unwrap_or_default();
        let mut group = Scene::new(name, SceneKind::Group);
        let parent = self.scene_mut(scene)?;
        let moved = top + 1
            - parent.items[..=top]
                .iter()
                .filter(|i| picked.contains(&i.id))
                .count();
        group.items = parent
            .items
            .iter()
            .filter(|i| picked.contains(&i.id))
            .cloned()
            .collect();
        parent.items.retain(|i| !picked.contains(&i.id));
        let source = Source::new(
            name,
            SourceKind::Group {
                scene: group.id,
                width: 0,
                height: 0,
            },
        );
        let item = SceneItem::new(source.id, Transform::native());
        let id = item.id;
        self.scene_mut(scene)?.items.insert(moved, item);
        let group_scene = group.id;
        self.scenes.push(group);
        self.sources.push(source);
        self.resize_group(group_scene, sizes)?;
        Ok(id)
    }

    /// Puts a group's items back in `scene` where the group was, each where it showed, with the
    /// group's rotation and scale folded into its own.
    pub fn ungroup(&mut self, scene: SceneId, item: SceneItemId) -> Result<()> {
        let group_item = self.item(scene, item)?.clone();
        let SourceKind::Group {
            scene: group_scene,
            width,
            height,
        } = self.source(group_item.source)?.kind
        else {
            return Err(SceneError::NotAGroup);
        };
        let matrix = item_matrix(&group_item.transform, (width, height)).draw;
        let (sx, sy) = matrix.axis_lengths();
        let children: Vec<SceneItem> = self
            .scene(group_scene)?
            .items
            .iter()
            .map(|child| {
                let mut child = child.clone();
                let t = &mut child.transform;
                (t.x, t.y) = matrix.apply((t.x, t.y));
                t.scale_x *= sx;
                t.scale_y *= sy;
                t.rotation += group_item.transform.rotation;
                child.id = SceneItemId::new();
                child
            })
            .collect();
        let parent = self.scene_mut(scene)?;
        let at = parent.position(item).ok_or(SceneError::ItemNotFound)?;
        parent.items.splice(at..=at, children);
        self.drop_orphan_items();
        Ok(())
    }

    /// Fits a group's size to the frames of its items: they shift so the top-left one starts at
    /// the group's origin and the group moves to keep them in place.
    pub fn resize_group(&mut self, group: SceneId, sizes: &[SourceSize]) -> Result<()> {
        let corners: Vec<(f32, f32)> = self
            .scene(group)?
            .items
            .iter()
            .flat_map(|item| {
                let frame = item_matrix(&item.transform, self.size_of(item, sizes)).frame;
                UNIT_CORNERS.map(|corner| frame.apply(corner))
            })
            .collect();
        if corners.is_empty() {
            return Ok(());
        }
        let fold = |pick: fn(f32, f32) -> f32, axis: fn(&(f32, f32)) -> f32, start: f32| {
            corners.iter().map(axis).fold(start, pick)
        };
        let min = (
            fold(f32::min, |c| c.0, f32::INFINITY),
            fold(f32::min, |c| c.1, f32::INFINITY),
        );
        let max = (
            fold(f32::max, |c| c.0, f32::NEG_INFINITY),
            fold(f32::max, |c| c.1, f32::NEG_INFINITY),
        );
        for item in &mut self.scene_mut(group)?.items {
            item.transform.x -= min.0;
            item.transform.y -= min.1;
        }
        let size = ((max.0 - min.0).ceil() as u32, (max.1 - min.1).ceil() as u32);
        let holder = self
            .sources
            .iter_mut()
            .find(|s| matches!(s.kind, SourceKind::Group { scene, .. } if scene == group))
            .ok_or(SceneError::NotAGroup)?;
        let SourceKind::Group { width, height, .. } = &mut holder.kind else {
            return Err(SceneError::NotAGroup);
        };
        let old = (*width, *height);
        (*width, *height) = size;
        let holder = holder.id;
        for item in self
            .scenes
            .iter_mut()
            .flat_map(|s| s.items.iter_mut())
            .filter(|i| i.source == holder && i.transform.bounds == Bounds::None)
        {
            let anchor = (
                along(item.transform.pos_align.x, min.0, max.0),
                along(item.transform.pos_align.y, min.1, max.1),
            );
            let matrix: Affine = item_matrix(&item.transform, old).draw;
            (item.transform.x, item.transform.y) = matrix.apply(anchor);
        }
        Ok(())
    }

    pub(crate) fn size_of(&self, item: &SceneItem, sizes: &[SourceSize]) -> (u32, u32) {
        let published = sizes
            .iter()
            .find(|s| s.source == item.source)
            .map(|s| (s.width, s.height));
        published.unwrap_or_else(|| match self.source(item.source).map(|s| &s.kind) {
            Ok(
                SourceKind::Color { width, height, .. } | SourceKind::Group { width, height, .. },
            ) => (*width, *height),
            _ => (0, 0),
        })
    }
}

fn along(align: Align, min: f32, max: f32) -> f32 {
    match align {
        Align::Start => min,
        Align::End => max,
        Align::Center => (max - min) * 0.5 + min,
    }
}

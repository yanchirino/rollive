#![allow(
    clippy::cast_precision_loss,
    reason = "canvas and source sizes are far below 2^24"
)]

use crate::bounds::Bounds;
use crate::collection::SceneCollection;
use crate::error::{Result, SceneError};
use crate::item_matrix::item_matrix;
use crate::scene::Scene;
use crate::scene_id::SceneId;
use crate::scene_item::SceneItem;
use crate::scene_item_id::SceneItemId;
use crate::scene_kind::SceneKind;
use crate::source_kind::SourceKind;
use crate::source_size::SourceSize;
use crate::transform::Transform;
use crate::vertical_canvas::VerticalCanvas;

/// An item covering more of the main canvas than this is a background, not an overlay.
const BACKGROUND_SHARE: f32 = 0.5;

impl SceneCollection {
    /// Adds the vertical canvas with one scene per main scene showing the same sources:
    /// backgrounds fill it cropped around their centre, overlays keep their size and their place
    /// relative to the edges. Groups are copied, since their items belong to one canvas. `main` is
    /// the main canvas's size.
    pub fn create_vertical(&mut self, main: (u32, u32), sizes: &[SourceSize]) -> Result<()> {
        if self.vertical.is_some() {
            return Err(SceneError::VerticalExists);
        }
        let (width, height) = VerticalCanvas::DEFAULT_SIZE;
        let mut program = None;
        let mut seeded = Vec::new();
        let mains: Vec<Scene> = self
            .scenes
            .iter()
            .filter(|s| s.kind == SceneKind::Scene)
            .cloned()
            .collect();
        for scene in mains {
            let mut copy = Scene::new(&scene.name, SceneKind::Vertical);
            for item in scene.items {
                let kind = &self.source(item.source)?.kind;
                if !kind.has_video() {
                    continue;
                }
                let is_group = matches!(kind, SourceKind::Group { .. });
                let transform = self.upright(&item, main, (width, height), sizes);
                copy.items.push(SceneItem {
                    id: SceneItemId::new(),
                    source: if is_group {
                        self.copy_source(item.source)?
                    } else {
                        item.source
                    },
                    transform,
                    ..item
                });
            }
            if scene.id == self.program {
                program = Some(copy.id);
            }
            seeded.push(copy);
        }
        let program = program.ok_or(SceneError::SceneNotFound)?;
        let at = self.end_of(SceneKind::Vertical);
        self.scenes.splice(at..at, seeded);
        self.vertical = Some(VerticalCanvas {
            width,
            height,
            program,
            preview: None,
            linked: true,
        });
        self.follow_main();
        Ok(())
    }

    /// Drops the vertical canvas and its scenes, with the sources nothing else shows.
    pub fn remove_vertical(&mut self) {
        self.vertical = None;
        self.vertical_snapshot = None;
        let (dropped, kept): (Vec<Scene>, Vec<Scene>) = std::mem::take(&mut self.scenes)
            .into_iter()
            .partition(|s| s.kind == SceneKind::Vertical);
        self.scenes = kept;
        let used: Vec<_> = self
            .scenes
            .iter()
            .flat_map(|s| s.items.iter().map(|i| i.source))
            .collect();
        self.sources.retain(|source| {
            let was_vertical = dropped
                .iter()
                .any(|s| s.items.iter().any(|i| i.source == source.id));
            used.contains(&source.id) || !was_vertical
        });
        self.drop_orphan_items();
    }

    pub fn add_vertical_scene(&mut self, name: &str) -> Result<SceneId> {
        self.vertical_mut()?;
        let scene = Scene::new(name, SceneKind::Vertical);
        let id = scene.id;
        let at = self.end_of(SceneKind::Vertical);
        self.scenes.insert(at, scene);
        Ok(id)
    }

    /// Linking takes effect at once: the vertical canvas follows what the main one shows and cues.
    pub fn link_vertical(&mut self, linked: bool) -> Result<()> {
        self.vertical_mut()?.linked = linked;
        self.follow_main();
        Ok(())
    }

    pub(crate) fn vertical_mut(&mut self) -> Result<&mut VerticalCanvas> {
        self.vertical.as_mut().ok_or(SceneError::NoVertical)
    }

    /// While linked, brings the vertical canvas in line with the main one; a main scene without a
    /// vertical one in its row leaves it as it is.
    pub(crate) fn follow_main(&mut self) {
        let program = self.linked_scene(self.program);
        let preview = self.preview.and_then(|id| self.linked_scene(id));
        if let Some(vertical) = self.vertical.as_mut().filter(|v| v.linked) {
            vertical.program = program.unwrap_or(vertical.program);
            vertical.preview = self.preview.and(preview.or(vertical.preview));
        }
    }

    fn upright(
        &self,
        item: &SceneItem,
        main: (u32, u32),
        canvas: (u32, u32),
        sizes: &[SourceSize],
    ) -> Transform {
        let old = item.transform;
        let main = (main.0.max(1) as f32, main.1.max(1) as f32);
        let canvas = (canvas.0 as f32, canvas.1 as f32);
        let source = self.size_of(item, sizes);
        let unmeasured = old.bounds == Bounds::None && (source.0 == 0 || source.1 == 0);
        let frame = item_matrix(&old, source).frame;
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|c| frame.apply(c));
        let x = extent(corners.map(|c| c.0));
        let y = extent(corners.map(|c| c.1));
        let shown = visible(x, main.0) * visible(y, main.1);
        if old.pending.is_some() || unmeasured || shown > main.0 * main.1 * BACKGROUND_SHARE {
            return Transform {
                crop: old.crop,
                flip_x: old.flip_x,
                flip_y: old.flip_y,
                bounds: Bounds::Fill,
                crop_to_bounds: true,
                ..Transform::fill(canvas.0, canvas.1)
            };
        }
        let size = (x.1 - x.0, y.1 - y.0);
        let shrink = (canvas.0 / size.0.max(1.0))
            .min(canvas.1 / size.1.max(1.0))
            .min(1.0);
        Transform {
            x: placed(x, main.0, canvas.0, shrink) + (old.x - x.0) * shrink,
            y: placed(y, main.1, canvas.1, shrink) + (old.y - y.0) * shrink,
            width: old.width * shrink,
            height: old.height * shrink,
            scale_x: old.scale_x * shrink,
            scale_y: old.scale_y * shrink,
            ..old
        }
    }
}

fn extent(values: [f32; 4]) -> (f32, f32) {
    (
        values.into_iter().fold(f32::INFINITY, f32::min),
        values.into_iter().fold(f32::NEG_INFINITY, f32::max),
    )
}

fn visible((start, end): (f32, f32), length: f32) -> f32 {
    (end.min(length) - start.max(0.0)).max(0.0)
}

/// Where a span starts on a canvas `to` long, keeping the share of free room it had before it on
/// one `from` long.
fn placed((start, end): (f32, f32), from: f32, to: f32, shrink: f32) -> f32 {
    let size = end - start;
    let room = from - size;
    let share = if room > 0.0 {
        (start / room).clamp(0.0, 1.0)
    } else {
        0.5
    };
    (to - size * shrink) * share
}

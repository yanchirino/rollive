use rollive_render::{Canvas, Rect};
use rollive_scene::SceneId;
use rollive_setup::{MultiviewLayout, MultiviewTile, Setup, multiview_cells};

use super::listed_scenes::listed_scenes;

/// Gap around each multiview cell, in base pixels.
const CELL_BORDER: f32 = 6.0;

/// One multiview cell on screen: the whole cell and the picture inset by its border.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedCell {
    pub tile: MultiviewTile,
    pub canvas: Canvas,
    /// The scene a scene cell shows.
    pub scene: Option<SceneId>,
    pub outer: Rect,
    pub inner: Rect,
}

/// The multiview's cells that show something, inside `area`; scene cells past the scene list
/// are left out.
#[allow(clippy::cast_precision_loss, reason = "canvas sizes are small")]
pub fn placed_cells(
    setup: &Setup,
    layout: MultiviewLayout,
    area: Rect,
    base: (u32, u32),
) -> Vec<PlacedCell> {
    let scenes = listed_scenes(setup);
    let border = CELL_BORDER * area.width / base.0.max(1) as f32;
    multiview_cells(layout)
        .into_iter()
        .filter_map(|cell| {
            let (canvas, scene) = match cell.tile {
                MultiviewTile::Preview => (Canvas::Preview, None),
                MultiviewTile::Program => (Canvas::Program, None),
                MultiviewTile::Scene { index } => {
                    let scene = *scenes.get(usize::try_from(index).ok()?)?;
                    (Canvas::Scene(scene), Some(scene))
                }
            };
            let outer = Rect {
                x: area.x + cell.x * area.width,
                y: area.y + cell.y * area.height,
                width: cell.width * area.width,
                height: cell.height * area.height,
            };
            let inner = Rect {
                x: outer.x + border,
                y: outer.y + border,
                width: (outer.width - 2.0 * border).max(1.0),
                height: (outer.height - 2.0 * border).max(1.0),
            };
            Some(PlacedCell {
                tile: cell.tile,
                canvas,
                scene,
                outer,
                inner,
            })
        })
        .collect()
}

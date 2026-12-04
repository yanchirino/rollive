use rollive_scene::SceneId;
use rollive_setup::{MultiviewLayout, Setup};

use super::placed_cell::placed_cells;
use super::projector_layout::fit;

/// The scene whose cell is at `point` in a multiview window of `size`; only scene cells answer.
pub fn multiview_hit(
    setup: &Setup,
    layout: MultiviewLayout,
    size: (u32, u32),
    (x, y): (f32, f32),
) -> Option<SceneId> {
    let base = setup.video.base();
    placed_cells(setup, layout, fit(base, size), base)
        .into_iter()
        .find(|cell| {
            let r = cell.outer;
            x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
        })
        .and_then(|cell| cell.scene)
}

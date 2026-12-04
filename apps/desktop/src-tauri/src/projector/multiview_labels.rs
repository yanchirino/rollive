use rollive_render::Rect;
use rollive_setup::{ProjectorKind, Setup};

use super::label_spot::LabelSpot;
use super::multiview_look::MultiviewLook;
use super::placed_cell::placed_cells;
use super::projector_layout::fit;
use super::tile_labels::TileLabels;

/// The labels of a multiview in `area`: preview, program and each scene's name, when the
/// options ask for them.
pub fn multiview_labels(
    setup: &Setup,
    look: &MultiviewLook,
    tiles: &TileLabels,
    area: Rect,
    base: (u32, u32),
) -> Vec<LabelSpot> {
    if !look.prefs.labels {
        return Vec::new();
    }
    placed_cells(setup, look.prefs.layout, area, base)
        .into_iter()
        .filter_map(|cell| {
            let text = match cell.scene {
                Some(scene) => setup.scenes.scene(scene).ok()?.name.clone(),
                None => tiles.of(cell.tile)?.to_owned(),
            };
            Some(LabelSpot {
                text,
                cell: cell.inner,
            })
        })
        .collect()
}

/// The labels a projector of `kind` and `size` pixels draws: only a multiview has any.
pub fn projector_labels(
    setup: &Setup,
    kind: ProjectorKind,
    size: (u32, u32),
    look: &MultiviewLook,
    tiles: &TileLabels,
) -> Vec<LabelSpot> {
    if kind != ProjectorKind::Multiview {
        return Vec::new();
    }
    let base = setup.video.base();
    multiview_labels(setup, look, tiles, fit(base, size), base)
}

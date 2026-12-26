use rollive_render::{Canvas, Present, Rect};
use rollive_scene::{OPAQUE_BLACK, SceneId, SceneKind};
use rollive_setup::{MultiviewTile, OutputCanvas, ProjectorKind, Setup};

use super::multiview_look::MultiviewLook;
use super::placed_cell::placed_cells;
use super::safe_area_layers::safe_area_layers;
use crate::preview::PreviewLayout;

/// Border of the scene cell on air.
const PROGRAM_TALLY: u32 = 0xd000_00ff;
/// Border of the scene cell cued in the preview, in studio mode.
const PREVIEW_TALLY: u32 = 0x00d0_00ff;

/// The base picture fitted inside `size`, centred, keeping its proportions.
#[allow(
    clippy::cast_precision_loss,
    reason = "window and canvas sizes are small"
)]
pub fn fit(base: (u32, u32), size: (u32, u32)) -> Rect {
    let (bw, bh) = (base.0.max(1) as f32, base.1.max(1) as f32);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let scale = (w / bw).min(h / bh);
    let (fw, fh) = (bw * scale, bh * scale);
    Rect {
        x: (w - fw) / 2.0,
        y: (h - fh) / 2.0,
        width: fw,
        height: fh,
    }
}

/// The multiview's cells inside `area`: each picture inset by its border, the scene on air and
/// the one cued framed in their colour, and the safe areas over the preview when asked for.
pub fn multiview_layers(
    setup: &Setup,
    look: &MultiviewLook,
    area: Rect,
    base: (u32, u32),
) -> Vec<Present> {
    let scenes = &setup.scenes;
    let mut layers = Vec::new();
    for cell in placed_cells(setup, look.prefs.layout, area, base) {
        let tally = match cell.scene {
            Some(scene) if scene == scenes.program => Some(PROGRAM_TALLY),
            Some(scene) if look.studio_mode && scenes.preview == Some(scene) => Some(PREVIEW_TALLY),
            _ => None,
        };
        if let Some(colour) = tally {
            layers.push(Present::Fill(colour, cell.outer));
        }
        layers.push(Present::Canvas(cell.canvas, cell.inner, None));
        if look.prefs.safe_area && cell.tile == MultiviewTile::Preview {
            layers.extend(safe_area_layers(cell.inner));
        }
    }
    layers
}

pub fn is_vertical(setup: &Setup, scene: SceneId) -> bool {
    setup
        .scenes
        .scene(scene)
        .is_ok_and(|s| s.kind == SceneKind::Vertical)
}

/// What a projector window of `size` pixels paints: black, then its picture fitted inside.
pub fn projector_layout(
    setup: &Setup,
    kind: ProjectorKind,
    size: (u32, u32),
    look: &MultiviewLook,
) -> PreviewLayout {
    let base = setup.video.base();
    #[allow(clippy::cast_precision_loss, reason = "window sizes are small")]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: size.0 as f32,
        height: size.1 as f32,
    };
    let mut layers = vec![Present::Fill(OPAQUE_BLACK, whole)];
    let single = |canvas| Present::Canvas(canvas, fit(base, size), None);
    match kind {
        ProjectorKind::Preview => layers.push(single(Canvas::Preview)),
        ProjectorKind::Program => layers.push(single(Canvas::Program)),
        ProjectorKind::Scene { scene } if is_vertical(setup, scene) => {
            let area = fit(setup.canvas_size(OutputCanvas::Vertical), size);
            layers.push(Present::Canvas(Canvas::VerticalScene(scene), area, None));
        }
        ProjectorKind::Scene { scene } => layers.push(single(Canvas::Scene(scene))),
        ProjectorKind::Source { source } => layers.push(single(Canvas::Source(source))),
        ProjectorKind::Multiview => {
            layers.extend(multiview_layers(setup, look, fit(base, size), base));
        }
    }
    PreviewLayout {
        layers,
        focus: None,
    }
}

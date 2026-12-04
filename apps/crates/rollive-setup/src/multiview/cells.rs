use super::multiview_cell::MultiviewCell;
use super::multiview_layout::MultiviewLayout;
use super::multiview_tile::MultiviewTile;

/// Where each cell of `layout` sits, preview and program first, then the scenes in order.
#[allow(clippy::cast_precision_loss, reason = "at most 25 cells")]
pub fn multiview_cells(layout: MultiviewLayout) -> Vec<MultiviewCell> {
    let (big, scene) = sizes(layout);
    let cell = |tile, (x, y): (f32, f32), size: f32| MultiviewCell {
        tile,
        x,
        y,
        width: size,
        height: size,
    };
    let mut cells = Vec::new();
    if !layout.scenes_only() {
        let (preview, program) = preview_program(layout, big);
        cells.push(cell(MultiviewTile::Preview, preview, big));
        cells.push(cell(MultiviewTile::Program, program, big));
    }
    for i in 0..layout.scenes() {
        let at = scene_at(layout, i, big, scene);
        let index = u32::try_from(i).unwrap_or(u32::MAX);
        cells.push(cell(MultiviewTile::Scene { index }, at, scene));
    }
    cells
}

/// The side of the preview/program cells and of the scene cells, as fractions.
fn sizes(layout: MultiviewLayout) -> (f32, f32) {
    use MultiviewLayout as L;
    let big = match layout {
        L::HorizontalTop24 | L::ScenesOnly9 => 1.0 / 3.0,
        L::ScenesOnly16 => 1.0 / 4.0,
        L::ScenesOnly25 => 1.0 / 5.0,
        _ => 1.0 / 2.0,
    };
    let scene = match layout {
        L::HorizontalTop18 => big / 3.0,
        L::ScenesOnly4 | L::ScenesOnly9 | L::ScenesOnly16 | L::ScenesOnly25 => big,
        _ => big / 2.0,
    };
    (big, scene)
}

fn preview_program(layout: MultiviewLayout, big: f32) -> ((f32, f32), (f32, f32)) {
    use MultiviewLayout as L;
    match layout {
        L::HorizontalTop24 => ((big / 2.0, 0.0), (big / 2.0 + big, 0.0)),
        L::VerticalLeft8 => ((0.0, big), (0.0, 0.0)),
        L::VerticalRight8 => ((big, big), (big, 0.0)),
        L::HorizontalBottom8 => ((0.0, big), (big, big)),
        _ => ((0.0, 0.0), (big, 0.0)),
    }
}

#[allow(clippy::cast_precision_loss, reason = "at most 25 cells")]
fn scene_at(layout: MultiviewLayout, i: usize, big: f32, size: f32) -> (f32, f32) {
    use MultiviewLayout as L;
    let grid = |columns: usize, top: f32| {
        (
            (i % columns) as f32 * size,
            top + (i / columns) as f32 * size,
        )
    };
    match layout {
        L::HorizontalTop18 | L::HorizontalTop24 => grid(6, big),
        L::VerticalLeft8 => (big + (i % 2) as f32 * size, (i / 2) as f32 * size),
        L::VerticalRight8 => ((i % 2) as f32 * size, (i / 2) as f32 * size),
        L::HorizontalBottom8 | L::ScenesOnly16 => grid(4, 0.0),
        L::ScenesOnly4 => grid(2, 0.0),
        L::ScenesOnly9 => grid(3, 0.0),
        L::ScenesOnly25 => grid(5, 0.0),
        L::HorizontalTop8 => grid(4, big),
    }
}

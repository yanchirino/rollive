use rollive_render::{Present, Rect};

const OUTLINE: u32 = 0xd0d0_d0ff;
const ACTION_SAFE: f32 = 0.035;
const GRAPHICS_SAFE: f32 = 0.05;
/// Inset of the 4:3 area inside a 16:9 picture.
const FOUR_BY_THREE_SAFE: f32 = 0.1625;
/// Length of the centre marks on the left, top and right edges.
const MARK: f32 = 0.1;
/// Line thickness as a fraction of the picture's height, never under one pixel.
const LINE: f32 = 1.0 / 540.0;

fn line(area: Rect, (x, y): (f32, f32), (width, height): (f32, f32)) -> Present {
    Present::Fill(
        OUTLINE,
        Rect {
            x: area.x + x * area.width,
            y: area.y + y * area.height,
            width: (width * area.width).max(1.0),
            height: (height * area.height).max(1.0),
        },
    )
}

fn frame(area: Rect, inset_x: f32, inset_y: f32, thick: (f32, f32)) -> [Present; 4] {
    let (w, h) = (1.0 - 2.0 * inset_x, 1.0 - 2.0 * inset_y);
    [
        line(area, (inset_x, inset_y), (w, thick.1)),
        line(area, (inset_x, 1.0 - inset_y - thick.1), (w, thick.1)),
        line(area, (inset_x, inset_y), (thick.0, h)),
        line(area, (1.0 - inset_x - thick.0, inset_y), (thick.0, h)),
    ]
}

/// The action-safe, graphics-safe and 4:3 frames and the centre marks over a picture in `area`.
pub fn safe_area_layers(area: Rect) -> Vec<Present> {
    let thick = (LINE * area.height / area.width.max(1.0), LINE);
    let mut layers = Vec::new();
    layers.extend(frame(area, ACTION_SAFE, ACTION_SAFE, thick));
    layers.extend(frame(area, GRAPHICS_SAFE, GRAPHICS_SAFE, thick));
    layers.extend(frame(area, FOUR_BY_THREE_SAFE, GRAPHICS_SAFE, thick));
    layers.push(line(area, (0.0, 0.5), (MARK, thick.1)));
    layers.push(line(area, (0.5, 0.0), (thick.0, MARK)));
    layers.push(line(area, (1.0 - MARK, 0.5), (MARK, thick.1)));
    layers
}

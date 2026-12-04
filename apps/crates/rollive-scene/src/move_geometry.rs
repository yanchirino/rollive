#![allow(clippy::cast_precision_loss, reason = "pixel sizes are far below 2^24")]

use crate::alignment::Alignment;
use crate::bounds::Bounds;
use crate::crop::Crop;
use crate::item_matrix::item_matrix;
use crate::lerp::lerp;
use crate::move_position::MovePosition;
use crate::transform::Transform;

const HALF_TURN: f32 = 180.0;
const FULL_TURN: f32 = 360.0;
const UNIT_SQUARE: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// `[min_x, min_y, max_x, max_y]` of what `t` covers on the canvas for a source of `size`.
fn extent(t: &Transform, size: (u32, u32)) -> [f32; 4] {
    let frame = item_matrix(t, size).frame;
    UNIT_SQUARE.iter().map(|p| frame.apply(*p)).fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[x0, y0, x1, y1], (x, y)| [x0.min(x), y0.min(y), x1.max(x), y1.max(y)],
    )
}

/// `t` at `zoom` times its size, around its anchor.
pub(crate) fn zoomed(t: &Transform, zoom: f32) -> Transform {
    Transform {
        scale_x: t.scale_x * zoom,
        scale_y: t.scale_y * zoom,
        width: t.width * zoom,
        height: t.height * zoom,
        ..*t
    }
}

/// `t` moved to `position` on a `canvas`-sized canvas; off-canvas positions leave it just out of
/// sight, whatever its rotation and alignment.
pub(crate) fn placed(
    t: &Transform,
    size: (u32, u32),
    position: MovePosition,
    canvas: (f32, f32),
) -> Transform {
    let [x0, y0, x1, y1] = extent(t, size);
    let (width, height) = canvas;
    let left = -x1;
    let right = width - x0;
    let top = -y1;
    let bottom = height - y0;
    let (dx, dy) = match position {
        MovePosition::InPlace => (0.0, 0.0),
        MovePosition::Center => ((width - x0 - x1) / 2.0, (height - y0 - y1) / 2.0),
        MovePosition::AwayFromCenter => away_from_center([x0, y0, x1, y1], canvas),
        MovePosition::TopLeft => (left, top),
        MovePosition::Top => (0.0, top),
        MovePosition::TopRight => (right, top),
        MovePosition::Right => (right, 0.0),
        MovePosition::BottomRight => (right, bottom),
        MovePosition::Bottom => (0.0, bottom),
        MovePosition::BottomLeft => (left, bottom),
        MovePosition::Left => (left, 0.0),
    };
    Transform {
        x: t.x + dx,
        y: t.y + dy,
        ..*t
    }
}

/// The shortest push along the ray from the canvas's centre through the extent's centre that
/// leaves the extent outside the canvas; straight left when both centres coincide.
fn away_from_center([x0, y0, x1, y1]: [f32; 4], (width, height): (f32, f32)) -> (f32, f32) {
    let (mut dx, mut dy) = ((x0 + x1 - width) / 2.0, (y0 + y1 - height) / 2.0);
    let length = dx.hypot(dy);
    if length <= f32::EPSILON {
        (dx, dy) = (-1.0, 0.0);
    } else {
        (dx, dy) = (dx / length, dy / length);
    }
    let along = |d: f32, low: f32, high: f32, size: f32| {
        if d > 0.0 {
            (size - low) / d
        } else if d < 0.0 {
            -high / d
        } else {
            f32::MAX
        }
    };
    let push = along(dx, x0, x1, width).min(along(dy, y0, y1, height));
    (dx * push, dy * push)
}

/// Brings two layouts of a pair to the same box type and anchor, without changing what either
/// draws, so their numbers can be blended.
pub(crate) fn matched(
    a: &mut Transform,
    a_size: (u32, u32),
    b: &mut Transform,
    b_size: (u32, u32),
) {
    match (a.bounds, b.bounds) {
        (Bounds::None, Bounds::None) => {}
        (Bounds::None, kind) => boxed(a, a_size, kind),
        (kind, Bounds::None) => boxed(b, b_size, kind),
        _ => {}
    }
    if a.pos_align != b.pos_align {
        centered(a, a_size);
        centered(b, b_size);
    }
}

/// A box exactly around the scaled picture, so `kind` draws it unchanged.
fn boxed(t: &mut Transform, size: (u32, u32), kind: Bounds) {
    let (width, height) = item_matrix(t, size).frame.axis_lengths();
    *t = Transform {
        bounds: kind,
        width,
        height,
        scale_x: 1.0,
        scale_y: 1.0,
        ..*t
    };
}

fn centered(t: &mut Transform, size: (u32, u32)) {
    let (x, y) = item_matrix(t, size).frame.apply((0.5, 0.5));
    *t = Transform {
        x,
        y,
        pos_align: Alignment::CENTER,
        ..*t
    };
}

/// The layout `t` of the way from `a` to `b`: numbers blended, the position along a quadratic
/// Bézier bent away from `center` by `curve`, rotation the short way round and the crop in whole
/// pixels; everything else as in `rest`.
pub(crate) fn between(
    (from, to): (&Transform, &Transform),
    t: f32,
    curve: f32,
    center: (f32, f32),
    rest: &Transform,
) -> Transform {
    let (left, top) = position((from.x, from.y), (to.x, to.y), t, curve, center);
    let turn = (to.rotation - from.rotation + HALF_TURN).rem_euclid(FULL_TURN) - HALF_TURN;
    let blend = |start: f32, end: f32| lerp(start, end, t);
    let crop = |start: f32, end: f32| blend(start, end).round();
    Transform {
        x: left,
        y: top,
        width: blend(from.width, to.width),
        height: blend(from.height, to.height),
        rotation: from.rotation + turn * t,
        crop: Crop {
            left: crop(from.crop.left, to.crop.left),
            top: crop(from.crop.top, to.crop.top),
            right: crop(from.crop.right, to.crop.right),
            bottom: crop(from.crop.bottom, to.crop.bottom),
        },
        scale_x: blend(from.scale_x, to.scale_x),
        scale_y: blend(from.scale_y, to.scale_y),
        ..*rest
    }
}

fn position(a: (f32, f32), b: (f32, f32), t: f32, curve: f32, center: (f32, f32)) -> (f32, f32) {
    if curve.abs() <= f32::EPSILON {
        return (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
    }
    let middle = (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
    let away = |m: f32, c: f32| if m < c { -1.0 } else { 1.0 };
    let control = (
        middle.0 + away(middle.0, center.0) * (b.1 - a.1).abs() * curve,
        middle.1 + away(middle.1, center.1) * (b.0 - a.0).abs() * curve,
    );
    let u = 1.0 - t;
    let bezier = |p0: f32, p1: f32, p2: f32| u * u * p0 + 2.0 * u * t * p1 + t * t * p2;
    (bezier(a.0, control.0, b.0), bezier(a.1, control.1, b.1))
}

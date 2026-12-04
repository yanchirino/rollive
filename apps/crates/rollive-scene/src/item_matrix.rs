#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel sizes are far below 2^24 and truncation is the layout rule being ported"
)]

use crate::affine::Affine;
use crate::align::Align;
use crate::alignment::Alignment;
use crate::bounds::Bounds;
use crate::transform::Transform;

/// A crop that leaves fewer pixels than this keeps this many instead of flipping the picture.
const OVERCROP_PIXELS: u32 = 2;
/// Overflow below this many canvas pixels is not worth cropping.
const CROP_TOLERANCE: f32 = 0.1;

/// How an item maps its source onto the canvas once the source's pixel size is known.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemMatrix {
    /// Maps the cropped picture, `[0, content.0] × [0, content.1]`, onto the canvas.
    pub draw: Affine,
    /// Maps the unit square onto the item's frame: its box, or its scaled picture without one.
    pub frame: Affine,
    /// Size of the cropped picture in source pixels.
    pub content: (f32, f32),
    /// Part of the source the picture shows, `[u0, v0, u1, v1]`.
    pub uv: [f32; 4],
    /// Scale the picture is drawn at.
    pub output_scale: (f32, f32),
}

#[derive(Debug, Clone, Copy, Default)]
struct Sides {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

/// Lays `t` out for a source of `size` pixels: crop, box type and alignment, then scale, the
/// anchor at `pos_align`, rotation around it and position. Flips mirror the picture in place.
pub fn item_matrix(t: &Transform, size: (u32, u32)) -> ItemMatrix {
    let crop = Sides {
        left: whole(t.crop.left),
        top: whole(t.crop.top),
        right: whole(t.crop.right),
        bottom: whole(t.crop.bottom),
    };
    let width = remaining(size.0, crop.left + crop.right);
    let height = remaining(size.1, crop.top + crop.bottom);
    let mut scale = (t.scale_x.abs(), t.scale_y.abs());
    let mut origin = (0.0, 0.0);
    let mut extra = Sides::default();
    let (cx, cy) = if t.bounds == Bounds::None {
        (
            pixels(width as f32 * scale.0),
            pixels(height as f32 * scale.1),
        )
    } else {
        bounds_data(t, (width, height), &mut origin, &mut scale, &mut extra)
    };
    if t.flip_x {
        std::mem::swap(&mut extra.left, &mut extra.right);
    }
    if t.flip_y {
        std::mem::swap(&mut extra.top, &mut extra.bottom);
    }
    add_alignment(&mut origin, t.pos_align, signed(cx), signed(cy));
    let left = crop.left + extra.left;
    let top = crop.top + extra.top;
    let content = (
        remaining(size.0, left + crop.right + extra.right) as f32,
        remaining(size.1, top + crop.bottom + extra.bottom) as f32,
    );
    let mirror = Affine {
        a: if t.flip_x { -1.0 } else { 1.0 },
        d: if t.flip_y { -1.0 } else { 1.0 },
        tx: if t.flip_x { content.0 } else { 0.0 },
        ty: if t.flip_y { content.1 } else { 0.0 },
        ..Affine::IDENTITY
    };
    let place = |scale: (f32, f32), origin: (f32, f32)| {
        Affine::scale(scale.0, scale.1)
            .then(Affine::translate(-origin.0, -origin.1))
            .then(Affine::rotate(t.rotation))
            .then(Affine::translate(t.x, t.y))
    };
    let frame_size = if t.bounds == Bounds::None {
        (width as f32 * scale.0, height as f32 * scale.1)
    } else {
        (t.width, t.height)
    };
    let mut frame_origin = (0.0, 0.0);
    add_alignment(
        &mut frame_origin,
        t.pos_align,
        frame_size.0 as i32,
        frame_size.1 as i32,
    );
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    ItemMatrix {
        draw: mirror.then(place(scale, origin)),
        frame: place(frame_size, frame_origin),
        content,
        uv: [
            left as f32 / w,
            top as f32 / h,
            (left as f32 + content.0) / w,
            (top as f32 + content.1) / h,
        ],
        output_scale: scale,
    }
}

/// Scales the picture into the box by its type and returns the box size; fills `extra` with what
/// cropping to the box removes, in source pixels and as if unflipped.
fn bounds_data(
    t: &Transform,
    cropped: (u32, u32),
    origin: &mut (f32, f32),
    scale: &mut (f32, f32),
    extra: &mut Sides,
) -> (u32, u32) {
    let bounds = (t.width, t.height);
    let mut width = cropped.0 as f32 * scale.0;
    let mut height = cropped.1 as f32 * scale.1;
    let mut kind = t.bounds;
    if kind == Bounds::MaxSize && (width > bounds.0 || height > bounds.1) {
        kind = Bounds::Fit;
    }
    match kind {
        Bounds::Fit | Bounds::Fill => {
            let mut use_width = bounds.0 / bounds.1 < width / height;
            if t.bounds == Bounds::Fill {
                use_width = !use_width;
            }
            let mul = if use_width {
                bounds.0 / width
            } else {
                bounds.1 / height
            };
            *scale = (scale.0 * mul, scale.1 * mul);
        }
        Bounds::ScaleToWidth => {
            let mul = bounds.0 / width;
            *scale = (scale.0 * mul, scale.1 * mul);
        }
        Bounds::ScaleToHeight => {
            let mul = bounds.1 / height;
            *scale = (scale.0 * mul, scale.1 * mul);
        }
        Bounds::Stretch => {
            *scale = (bounds.0 / cropped.0 as f32, bounds.1 / cropped.1 as f32);
        }
        Bounds::None | Bounds::MaxSize => {}
    }
    width = cropped.0 as f32 * scale.0;
    height = cropped.1 as f32 * scale.1;
    let width_diff = bounds.0 - width;
    let height_diff = bounds.1 - height;
    add_alignment(
        origin,
        t.bounds_align,
        (-width_diff) as i32,
        (-height_diff) as i32,
    );
    let crops = t.crop_to_bounds
        && matches!(
            t.bounds,
            Bounds::Fill | Bounds::ScaleToWidth | Bounds::ScaleToHeight
        );
    if crops && (width_diff < -CROP_TOLERANCE || height_diff < -CROP_TOLERANCE) {
        let crop_width = width_diff < -CROP_TOLERANCE;
        let (diff, axis_scale, align) = if crop_width {
            (width_diff, scale.0, t.bounds_align.x)
        } else {
            (height_diff, scale.1, t.bounds_align.y)
        };
        let overdraw = (diff / axis_scale).abs();
        let before = overdraw * align.share();
        let (start, end) = (whole(before), whole(overdraw - before));
        if crop_width {
            (extra.left, extra.right) = (start, end);
            origin.0 = 0.0;
        } else {
            (extra.top, extra.bottom) = (start, end);
            origin.1 = 0.0;
        }
    }
    (pixels(bounds.0), pixels(bounds.1))
}

/// Offset of the `align` anchor inside a `cx`×`cy` rectangle, halving with integer division.
fn add_alignment(v: &mut (f32, f32), align: Alignment, cx: i32, cy: i32) {
    let offset = |align: Align, size: i32| match align {
        Align::Start => 0.0,
        Align::Center => (size / 2) as f32,
        Align::End => size as f32,
    };
    v.0 += offset(align.x, cx);
    v.1 += offset(align.y, cy);
}

fn remaining(size: u32, cropped: u32) -> u32 {
    if cropped > size {
        OVERCROP_PIXELS
    } else {
        size - cropped
    }
}

fn whole(value: f32) -> u32 {
    value.max(0.0).round() as u32
}

fn pixels(value: f32) -> u32 {
    value.max(0.0) as u32
}

fn signed(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#![allow(
    clippy::cast_precision_loss,
    reason = "texture sizes are far below 2^24, exact as f32"
)]

use rollive_scene::{Bounds, Crop, Transform};

use super::rect::Rect;

/// Lays a `texture`-sized picture stretched over `rect` so only what falls inside `clip` is
/// drawn: whole texture pixels are cropped and the drawn rectangle follows them, so the picture
/// never shifts while the view pans. `None` when nothing is visible.
pub fn clipped(rect: Rect, clip: Rect, texture: (u32, u32)) -> Option<Transform> {
    let left = rect.x.max(clip.x);
    let top = rect.y.max(clip.y);
    let right = (rect.x + rect.width).min(clip.x + clip.width);
    let bottom = (rect.y + rect.height).min(clip.y + clip.height);
    if right <= left || bottom <= top || rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }
    let (tw, th) = (texture.0 as f32, texture.1 as f32);
    let (kx, ky) = (rect.width / tw, rect.height / th);
    let crop = Crop {
        left: ((left - rect.x) / kx).floor(),
        top: ((top - rect.y) / ky).floor(),
        right: ((rect.x + rect.width - right) / kx).floor(),
        bottom: ((rect.y + rect.height - bottom) / ky).floor(),
    };
    let x = rect.x + crop.left * kx;
    let y = rect.y + crop.top * ky;
    Some(Transform {
        x,
        y,
        bounds: Bounds::Stretch,
        crop,
        ..Transform::fill(
            (tw - crop.left - crop.right) * kx,
            (th - crop.top - crop.bottom) * ky,
        )
    })
}

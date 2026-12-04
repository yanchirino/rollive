use rollive_media::Frame;
use rollive_scene::SlideTransition;

use super::slide_view::SlideView;

const BYTES_PER_PIXEL: usize = 4;
const LEVELS: f32 = 255.0;

/// Fits `image` inside `size` keeping its aspect ratio, centred on a transparent picture of
/// exactly `size`.
pub fn fit_slide(image: &Frame, size: (u32, u32)) -> Frame {
    let (width, height) = size;
    let mut out = vec![0_u8; width as usize * height as usize * BYTES_PER_PIXEL];
    if image.width > 0 && image.height > 0 {
        let scale = (f64::from(width) / f64::from(image.width))
            .min(f64::from(height) / f64::from(image.height));
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "within the slide size"
        )]
        let (fit_w, fit_h) = (
            ((f64::from(image.width) * scale).round() as u32).clamp(1, width),
            ((f64::from(image.height) * scale).round() as u32).clamp(1, height),
        );
        let (left, top) = ((width - fit_w) / 2, (height - fit_h) / 2);
        for y in 0..fit_h {
            let source_y = y as usize * image.height as usize / fit_h as usize;
            for x in 0..fit_w {
                let source_x = x as usize * image.width as usize / fit_w as usize;
                let from = (source_y * image.width as usize + source_x) * BYTES_PER_PIXEL;
                let to =
                    ((top + y) as usize * width as usize + (left + x) as usize) * BYTES_PER_PIXEL;
                out[to..to + BYTES_PER_PIXEL]
                    .copy_from_slice(&image.rgba[from..from + BYTES_PER_PIXEL]);
            }
        }
    }
    Frame {
        width,
        height,
        rgba: out,
    }
}

/// The picture of `view` at `size`; slides are already fitted to `size` and a missing one is
/// transparent.
pub fn compose(
    view: SlideView,
    transition: SlideTransition,
    size: (u32, u32),
    slide: &dyn Fn(usize) -> Option<Frame>,
) -> Frame {
    let blank = || Frame {
        width: size.0,
        height: size.1,
        rgba: vec![0; size.0 as usize * size.1 as usize * BYTES_PER_PIXEL],
    };
    let target = view.to.and_then(slide).unwrap_or_else(blank);
    if view.progress >= 1.0 || transition == SlideTransition::Cut {
        return target;
    }
    let outgoing = view.from.and_then(slide).unwrap_or_else(blank);
    match transition {
        SlideTransition::Fade | SlideTransition::Cut => fade(&outgoing, &target, view.progress),
        SlideTransition::Swipe => shifted(&target, &outgoing, view.progress, false),
        SlideTransition::Slide => shifted(&target, &outgoing, view.progress, true),
    }
}

/// Blends premultiplied colour, so fading to or from nothing keeps the colour of what fades.
fn fade(from: &Frame, to: &Frame, progress: f32) -> Frame {
    let mut rgba = vec![0_u8; to.rgba.len()];
    for ((out, a), b) in rgba
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(from.rgba.as_chunks::<4>().0)
        .zip(to.rgba.as_chunks::<4>().0)
    {
        let (alpha_a, alpha_b) = (f32::from(a[3]) / LEVELS, f32::from(b[3]) / LEVELS);
        let alpha = alpha_a + (alpha_b - alpha_a) * progress;
        if alpha <= 0.0 {
            continue;
        }
        for channel in 0..3 {
            let premultiplied_a = f32::from(a[channel]) * alpha_a;
            let premultiplied_b = f32::from(b[channel]) * alpha_b;
            let mixed = premultiplied_a + (premultiplied_b - premultiplied_a) * progress;
            out[channel] = to_byte(mixed / alpha);
        }
        out[3] = to_byte(alpha * LEVELS);
    }
    Frame {
        width: to.width,
        height: to.height,
        rgba,
    }
}

/// The outgoing slide leaves to the left; with `push` the incoming one follows it in from the
/// right, otherwise it lies underneath and is uncovered.
fn shifted(incoming: &Frame, outgoing: &Frame, progress: f32, push: bool) -> Frame {
    let width = incoming.width as usize;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "within the slide width"
    )]
    let offset = ((width as f32) * progress).round() as usize;
    let row = width * BYTES_PER_PIXEL;
    let mut rgba = if push {
        vec![0_u8; incoming.rgba.len()]
    } else {
        incoming.rgba.clone()
    };
    for ((out, old), new) in rgba
        .chunks_mut(row)
        .zip(outgoing.rgba.chunks(row))
        .zip(incoming.rgba.chunks(row))
    {
        let moved = offset.min(width);
        let kept = width - moved;
        if push {
            out[kept * BYTES_PER_PIXEL..].copy_from_slice(&new[..moved * BYTES_PER_PIXEL]);
        }
        for x in 0..kept {
            let from = (x + offset) * BYTES_PER_PIXEL;
            let to = x * BYTES_PER_PIXEL;
            over(
                &mut out[to..to + BYTES_PER_PIXEL],
                &old[from..from + BYTES_PER_PIXEL],
            );
        }
    }
    Frame {
        width: incoming.width,
        height: incoming.height,
        rgba,
    }
}

/// Straight-alpha `top` drawn over `under`.
fn over(under: &mut [u8], top: &[u8]) {
    let top_alpha = f32::from(top[3]) / LEVELS;
    let under_alpha = f32::from(under[3]) / LEVELS * (1.0 - top_alpha);
    let alpha = top_alpha + under_alpha;
    if alpha <= 0.0 {
        return;
    }
    for channel in 0..3 {
        let mixed = f32::from(top[channel]) * top_alpha + f32::from(under[channel]) * under_alpha;
        under[channel] = to_byte(mixed / alpha);
    }
    under[3] = to_byte(alpha * LEVELS);
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a byte"
)]
fn to_byte(value: f32) -> u8 {
    value.round().clamp(0.0, LEVELS) as u8
}

use bytemuck::{Pod, Zeroable};
use rollive_scene::{FilterKind, MaskMode};

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;
use super::packed_color::linear_rgb;

const STRETCHED: [f32; 4] = [1.0, 1.0, 0.0, 0.0];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Linear tint in `rgb`, opacity in `a`.
    color: [f32; 4],
    /// Source coordinates map to the image as `uv * xy + zw`.
    map: [f32; 4],
    /// Mode index in `x`, in the order the shader switches on.
    mode: [f32; 4],
}

/// `None` until the image is loaded, so the picture passes through.
pub fn pass(kind: &FilterKind, size: (u32, u32), mask: Option<(u32, u32)>) -> Option<FilterPass> {
    let FilterKind::ImageMask {
        mode,
        color,
        opacity,
        stretch,
        ..
    } = *kind
    else {
        return None;
    };
    let mask = mask?;
    let [r, g, b] = linear_rgb(color);
    let uniforms = Uniforms {
        color: [r, g, b, opacity],
        map: if stretch { STRETCHED } else { fit(size, mask) },
        mode: [mode_index(mode), 0.0, 0.0, 0.0],
    };
    Some(FilterPass::new(FilterShader::ImageMask, &uniforms, size))
}

/// Scales the image to fit inside the source keeping its aspect, centred.
#[allow(
    clippy::cast_precision_loss,
    reason = "texture sizes are far below 2^24"
)]
fn fit(size: (u32, u32), mask: (u32, u32)) -> [f32; 4] {
    let source = [size.0.max(1) as f32, size.1.max(1) as f32];
    let image = [mask.0.max(1) as f32, mask.1.max(1) as f32];
    let fix = if source[0] / source[1] < image[0] / image[1] {
        source[0] / image[0]
    } else {
        source[1] / image[1]
    };
    let fitted = image.map(|v| v * fix);
    let offset: [f32; 2] = std::array::from_fn(|i| (fitted[i] - source[i]) * 0.5 / fitted[i]);
    [
        source[0] / fitted[0],
        source[1] / fitted[1],
        offset[0],
        offset[1],
    ]
}

fn mode_index(mode: MaskMode) -> f32 {
    match mode {
        MaskMode::AlphaFromColor => 0.0,
        MaskMode::AlphaFromAlpha => 1.0,
        MaskMode::Multiply => 2.0,
        MaskMode::Add => 3.0,
        MaskMode::Subtract => 4.0,
    }
}

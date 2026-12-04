use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Output coordinates map to the source as `uv * xy + zw`, one pixel to one pixel.
    map: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::CropPad {
        relative,
        left,
        top,
        right,
        bottom,
        width,
        height,
    } = *kind
    else {
        return None;
    };
    let (w, h) = (i64::from(size.0), i64::from(size.1));
    let (out_w, out_h) = if relative {
        (
            w - i64::from(left) - i64::from(right),
            h - i64::from(top) - i64::from(bottom),
        )
    } else {
        (i64::from(width), i64::from(height))
    };
    let out = (clamp_size(out_w), clamp_size(out_h));
    #[allow(
        clippy::cast_precision_loss,
        reason = "sizes and offsets are far below 2^24"
    )]
    let map = [
        out.0 as f32 / w.max(1) as f32,
        out.1 as f32 / h.max(1) as f32,
        left as f32 / w.max(1) as f32,
        top as f32 / h.max(1) as f32,
    ];
    Some(FilterPass::new(
        FilterShader::CropPad,
        &Uniforms { map },
        out,
    ))
}

fn clamp_size(pixels: i64) -> u32 {
    u32::try_from(pixels.max(1)).unwrap_or(u32::MAX)
}

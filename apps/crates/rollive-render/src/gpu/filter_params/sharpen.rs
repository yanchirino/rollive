use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Texel size in `xy`, amount in `z`.
    settings: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::Sharpen { amount } = *kind else {
        return None;
    };
    #[allow(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    let settings = [
        1.0 / size.0.max(1) as f32,
        1.0 / size.1.max(1) as f32,
        amount,
        0.0,
    ];
    Some(FilterPass::new(
        FilterShader::Sharpen,
        &Uniforms { settings },
        size,
    ))
}

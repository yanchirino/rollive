use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Maximum, maximum smoothing, minimum and minimum smoothing.
    range: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::LumaKey {
        max,
        max_smooth,
        min,
        min_smooth,
    } = *kind
    else {
        return None;
    };
    let uniforms = Uniforms {
        range: [max, max_smooth, min, min_smooth],
    };
    Some(FilterPass::new(FilterShader::LumaKey, &uniforms, size))
}

use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;
use super::key_adjust::key_adjust;
use super::key_color::{PER_MILLE, key_rgb};

const BLUE: [f32; 3] = [0.0, 0.0, 1.0];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// sRGB-encoded key colour.
    key: [f32; 4],
    /// Similarity and smoothness in `xy`.
    settings: [f32; 4],
    adjust: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::ColorKey {
        color,
        similarity,
        smoothness,
        adjust,
    } = *kind
    else {
        return None;
    };
    let [r, g, b] = key_rgb(color, BLUE);
    let uniforms = Uniforms {
        key: [r, g, b, 1.0],
        settings: [similarity / PER_MILLE, smoothness / PER_MILLE, 0.0, 0.0],
        adjust: key_adjust(adjust),
    };
    Some(FilterPass::new(FilterShader::ColorKey, &uniforms, size))
}

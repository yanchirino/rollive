use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;
use super::key_adjust::key_adjust;
use super::key_color::{PER_MILLE, key_rgb};

/// BT.709 limited-range Cb and Cr of an sRGB-encoded colour: `dot(rgb, xyz) + w`.
const CB: [f32; 4] = [-0.100_644, -0.338_572, 0.439_216, 0.501_961];
const CR: [f32; 4] = [0.439_216, -0.398_942, -0.040_274, 0.501_961];
/// `#0099FF`.
const BLUE: [f32; 3] = [0.0, 0.6, 1.0];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    cb: [f32; 4],
    cr: [f32; 4],
    /// Key Cb/Cr in `xy`, texel size in `zw`.
    key: [f32; 4],
    /// Similarity, smoothness and spill in `xyz`.
    settings: [f32; 4],
    adjust: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::ChromaKey {
        color,
        similarity,
        smoothness,
        spill,
        adjust,
    } = *kind
    else {
        return None;
    };
    let rgb = key_rgb(color, BLUE);
    let chroma = |v: [f32; 4]| v[0] * rgb[0] + v[1] * rgb[1] + v[2] * rgb[2] + v[3];
    #[allow(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    let texel = [1.0 / size.0.max(1) as f32, 1.0 / size.1.max(1) as f32];
    let uniforms = Uniforms {
        cb: CB,
        cr: CR,
        key: [chroma(CB), chroma(CR), texel[0], texel[1]],
        settings: [
            similarity / PER_MILLE,
            smoothness / PER_MILLE,
            spill / PER_MILLE,
            0.0,
        ],
        adjust: key_adjust(adjust),
    };
    Some(FilterPass::new(FilterShader::ChromaKey, &uniforms, size))
}

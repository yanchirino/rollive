use bytemuck::{Pod, Zeroable};
use rollive_media::LutDim;
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

const FULL_MIN: [f32; 3] = [0.0; 3];
const FULL_MAX: [f32; 3] = [1.0; 3];

/// A loaded colour table, without its texels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LutShape {
    pub dim: LutDim,
    pub size: u32,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Maps an sRGB-encoded colour to texture coordinates: `rgb * scale + offset`.
    scale: [f32; 4],
    offset: [f32; 4],
    domain_min: [f32; 4],
    domain_max: [f32; 4],
    /// Amount, passthrough alpha (0/1) and 1D table (0/1).
    settings: [f32; 4],
}

/// `None` until the table is loaded, so the picture passes through.
pub fn pass(kind: &FilterKind, size: (u32, u32), lut: Option<LutShape>) -> Option<FilterPass> {
    let FilterKind::Lut {
        amount,
        passthrough_alpha,
        ..
    } = *kind
    else {
        return None;
    };
    let lut = lut?;
    #[allow(
        clippy::cast_precision_loss,
        reason = "tables are at most a few hundred wide"
    )]
    let width = lut.size as f32;
    let [min, max] = [lut.domain_min, lut.domain_max];
    let scale: [f32; 3] = std::array::from_fn(|i| (width - 1.0) / (max[i] - min[i]));
    let full = min == FULL_MIN && max == FULL_MAX;
    let passthrough = passthrough_alpha && amount >= 1.0 && lut.dim == LutDim::D3 && full;
    let uniforms = Uniforms {
        scale: extend(scale.map(|s| s / width)),
        offset: extend(std::array::from_fn(|i| (0.5 - min[i] * scale[i]) / width)),
        domain_min: extend(min),
        domain_max: extend(max),
        settings: [
            amount,
            f32::from(u8::from(passthrough)),
            f32::from(u8::from(lut.dim == LutDim::D1)),
            0.0,
        ],
    };
    Some(FilterPass::new(FilterShader::Lut, &uniforms, size))
}

fn extend([x, y, z]: [f32; 3]) -> [f32; 4] {
    [x, y, z, 0.0]
}

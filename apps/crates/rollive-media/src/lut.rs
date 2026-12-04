use half::f16;

use crate::lut_dim::LutDim;

/// A colour lookup table as linear-light RGBA texels, indexed by sRGB-encoded colour inside
/// `domain_min..=domain_max`.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut {
    pub dim: LutDim,
    pub size: u32,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
    pub texels: Vec<f16>,
}

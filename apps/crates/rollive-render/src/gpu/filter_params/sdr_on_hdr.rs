use bytemuck::{Pod, Zeroable};
use rollive_scene::{FilterKind, SdrGamma};

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Gamma mode, multiplier and power.
    settings: [f32; 4],
}

/// Brightens SDR content so its white lands at the filter's white level on a canvas whose 1.0
/// is `canvas_white_nits`.
#[allow(clippy::cast_precision_loss, reason = "nit levels are far below 2^24")]
pub fn pass(kind: &FilterKind, size: (u32, u32), canvas_white_nits: f32) -> Option<FilterPass> {
    let FilterKind::SdrOnHdr {
        gamma,
        sdr_white_level_nits,
        power,
    } = *kind
    else {
        return None;
    };
    let mode = match gamma {
        SdrGamma::Srgb => 0.0,
        SdrGamma::Power => 1.0,
    };
    let multiplier = sdr_white_level_nits as f32 / canvas_white_nits.max(1.0);
    Some(FilterPass::new(
        FilterShader::SdrOnHdr,
        &Uniforms {
            settings: [mode, multiplier, power, 0.0],
        },
        size,
    ))
}

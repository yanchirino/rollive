use bytemuck::{Pod, Zeroable};
use rollive_media::units::PQ_PEAK_NITS;
use rollive_scene::{FilterKind, ToneTransform};

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Mode, multiplier, input and output maxima in nits.
    settings: [f32; 4],
}

/// The canvas holds 1.0 at `canvas_white_nits`; Reinhard maps the filter's SDR white to 1.0,
/// the max-RGB curves work in nits over the PQ peak.
#[allow(clippy::cast_precision_loss, reason = "nit levels are far below 2^24")]
pub fn pass(kind: &FilterKind, size: (u32, u32), canvas_white_nits: f32) -> Option<FilterPass> {
    let FilterKind::HdrTonemap {
        transform,
        sdr_white_level_nits,
        hdr_input_maximum_nits,
        hdr_output_maximum_nits,
        sdr_input_maximum_nits,
        sdr_output_maximum_nits,
    } = *kind
    else {
        return None;
    };
    let (mode, multiplier, input, output) = match transform {
        ToneTransform::SdrReinhard => (
            0.0,
            canvas_white_nits / sdr_white_level_nits.max(1) as f32,
            0.0,
            0.0,
        ),
        ToneTransform::HdrMaxRgb => (
            1.0,
            canvas_white_nits / PQ_PEAK_NITS,
            hdr_input_maximum_nits as f32,
            hdr_output_maximum_nits.max(1) as f32,
        ),
        ToneTransform::SdrMaxRgb => (
            2.0,
            canvas_white_nits / PQ_PEAK_NITS,
            sdr_input_maximum_nits as f32,
            sdr_output_maximum_nits.max(1) as f32,
        ),
    };
    Some(FilterPass::new(
        FilterShader::HdrTonemap,
        &Uniforms {
            settings: [mode, multiplier, input, output],
        },
        size,
    ))
}

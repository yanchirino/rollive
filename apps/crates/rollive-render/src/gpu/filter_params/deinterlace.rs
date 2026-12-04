use bytemuck::{Pod, Zeroable};
use rollive_scene::{Deinterlace, DeinterlaceMode, FieldOrder};

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    dimensions: [f32; 4],
    settings: [f32; 4],
}

/// The pass that deinterlaces a `size` picture; `second_field` picks the later field of the
/// rate-doubling modes. `None` when deinterlacing is off.
#[allow(
    clippy::cast_precision_loss,
    reason = "picture sizes are far below 2^24"
)]
pub fn pass(settings: Deinterlace, size: (u32, u32), second_field: bool) -> Option<FilterPass> {
    let mode = match settings.mode {
        DeinterlaceMode::Disable => return None,
        DeinterlaceMode::Discard => 0.0,
        DeinterlaceMode::Retro => 1.0,
        DeinterlaceMode::Blend => 2.0,
        DeinterlaceMode::Blend2x => 3.0,
        DeinterlaceMode::Linear => 4.0,
        DeinterlaceMode::Linear2x => 5.0,
        DeinterlaceMode::Yadif => 6.0,
        DeinterlaceMode::Yadif2x => 7.0,
    };
    let top_first = if settings.field_order == FieldOrder::Top {
        1.0
    } else {
        0.0
    };
    let uniforms = Uniforms {
        dimensions: [size.0 as f32, size.1 as f32, 0.0, 0.0],
        settings: [mode, top_first, if second_field { 1.0 } else { 0.0 }, 0.0],
    };
    Some(FilterPass::new(FilterShader::Deinterlace, &uniforms, size))
}

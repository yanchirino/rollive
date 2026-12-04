use rollive_scene::{FilterKind, ScaleResolution, ScaleSampling};

use super::super::filter_shader::FilterShader;
use super::super::scale_uniforms::ScaleUniforms;
use super::filter_pass::FilterPass;
use crate::layout::Kernel;

/// Aspect ratios closer than this count as equal, leaving the source untouched.
const ASPECT_EPSILON: f64 = 1e-4;

/// `None` when the resolution leaves the size as it is, so the picture passes through.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "sizes are far below 2^24 and positive"
)]
pub fn pass(kind: &FilterKind, size: (u32, u32), canvas: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::Scale {
        sampling,
        resolution,
        undistort,
    } = *kind
    else {
        return None;
    };
    let (cx, cy) = (size.0.max(1), size.1.max(1));
    let old_aspect = f64::from(cx) / f64::from(cy);
    let (target, aspect_only) = match resolution {
        ScaleResolution::None => return None,
        ScaleResolution::Base => (canvas, false),
        ScaleResolution::Size { width, height } => ((width, height), false),
        ScaleResolution::Aspect { width, height } => ((width, height), true),
    };
    let new_aspect = f64::from(target.0.max(1)) / f64::from(target.1.max(1));
    let out = if !aspect_only {
        target
    } else if (old_aspect - new_aspect).abs() <= ASPECT_EPSILON {
        return None;
    } else if new_aspect > old_aspect {
        ((f64::from(cy) * new_aspect) as u32, cy)
    } else {
        (cx, (f64::from(cx) / new_aspect) as u32)
    };
    let kernel = match sampling {
        ScaleSampling::Point => Kernel::Point,
        ScaleSampling::Bilinear => Kernel::Bilinear,
        ScaleSampling::Bicubic => Kernel::Bicubic,
        ScaleSampling::Lanczos => Kernel::Lanczos,
        ScaleSampling::Area => Kernel::Area,
    }
    .for_scale(out.0 < cx / 2 || out.1 < cy / 2);
    let undistorts = undistort && matches!(kernel, Kernel::Bicubic | Kernel::Lanczos);
    let factor = if undistorts {
        (new_aspect / old_aspect) as f32
    } else {
        1.0
    };
    let out = (out.0.max(1), out.1.max(1));
    let uniforms = ScaleUniforms {
        input: [cx as f32, cy as f32, 1.0 / cx as f32, 1.0 / cy as f32],
        output: [1.0 / out.0 as f32, 1.0 / out.1 as f32, 0.0, 0.0],
        settings: [kernel.code(), factor, 0.0, 0.0],
    };
    Some(FilterPass::new(FilterShader::Scale, &uniforms, out))
}

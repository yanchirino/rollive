use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::filter_pass::FilterPass;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Output coordinates map to the source as `uv * xy + zw`.
    map: [f32; 4],
    /// Looping (0/1) in `x`.
    settings: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32), offset: [f32; 2]) -> Option<FilterPass> {
    let FilterKind::Scroll {
        looping,
        limit_width,
        width,
        limit_height,
        height,
        ..
    } = *kind
    else {
        return None;
    };
    let out = (
        if limit_width { width } else { size.0 },
        if limit_height { height } else { size.1 },
    );
    #[allow(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    let map = [
        out.0.max(1) as f32 / size.0.max(1) as f32,
        out.1.max(1) as f32 / size.1.max(1) as f32,
        offset[0],
        offset[1],
    ];
    let uniforms = Uniforms {
        map,
        settings: [f32::from(u8::from(looping)), 0.0, 0.0, 0.0],
    };
    Some(FilterPass::new(FilterShader::Scroll, &uniforms, out))
}

/// Moves a scroll filter's offset (in fractions of the `size` it scrolls) by `seconds` of its
/// speed; a stopped axis returns to the start and, without looping, the picture stops at its end.
pub fn advance(kind: &FilterKind, size: (u32, u32), offset: [f32; 2], seconds: f32) -> [f32; 2] {
    let FilterKind::Scroll {
        horizontal,
        vertical,
        looping,
        ..
    } = *kind
    else {
        return offset;
    };
    #[allow(
        clippy::cast_precision_loss,
        reason = "texture sizes are far below 2^24"
    )]
    let pixels = [size.0.max(1) as f32, size.1.max(1) as f32];
    let mut next = [0.0; 2];
    for (axis, speed) in [horizontal, vertical].into_iter().enumerate() {
        if speed == 0.0 {
            continue;
        }
        let moved = offset[axis] + speed * seconds / pixels[axis];
        next[axis] = if looping {
            moved.rem_euclid(1.0)
        } else {
            moved.clamp(-1.0, 1.0)
        };
    }
    next
}

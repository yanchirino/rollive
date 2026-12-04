use rollive_scene::BlendMode;
use wgpu::{BlendComponent, BlendFactor as F, BlendOperation as Op, BlendState};

/// The blend equations of each mode for premultiplied colour.
pub fn blend_state(mode: BlendMode) -> BlendState {
    let both = |src, dst, operation| BlendComponent {
        src_factor: src,
        dst_factor: dst,
        operation,
    };
    let same = |src, dst, operation| BlendState {
        color: both(src, dst, operation),
        alpha: both(src, dst, operation),
    };
    match mode {
        BlendMode::Normal => same(F::One, F::OneMinusSrcAlpha, Op::Add),
        BlendMode::Additive => same(F::One, F::One, Op::Add),
        BlendMode::Subtract => same(F::One, F::One, Op::ReverseSubtract),
        BlendMode::Screen => BlendState {
            color: both(F::One, F::OneMinusSrc, Op::Add),
            alpha: both(F::One, F::OneMinusSrcAlpha, Op::Add),
        },
        BlendMode::Multiply => BlendState {
            color: both(F::Dst, F::OneMinusSrcAlpha, Op::Add),
            alpha: both(F::DstAlpha, F::OneMinusSrcAlpha, Op::Add),
        },
        BlendMode::Lighten => same(F::One, F::One, Op::Max),
        BlendMode::Darken => same(F::One, F::One, Op::Min),
    }
}

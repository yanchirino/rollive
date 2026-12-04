use rollive_scene::KeyAdjust;

use super::curves::{contrast_factor, gamma_exponent};

/// `opacity, contrast gain, brightness, gamma exponent` as the key shaders read them.
pub fn key_adjust(adjust: KeyAdjust) -> [f32; 4] {
    [
        adjust.opacity,
        contrast_factor(adjust.contrast),
        adjust.brightness,
        gamma_exponent(adjust.gamma),
    ]
}

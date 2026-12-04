use crate::srgb::{linear_to_srgb, srgb_to_linear};

use crate::units::OPAQUE;
const LEVELS: f32 = 255.0;

/// Rewrites straight-alpha RGBA8 pixels so that blending them in linear light shows them as if
/// their alpha had been premultiplied on the encoded values, the default for images and media.
/// Fully opaque and fully transparent pixels are left alone.
pub fn encoded_alpha(rgba: &mut [u8]) {
    let decoded: Vec<f32> = (0..=u8::MAX)
        .map(|v| srgb_to_linear(f32::from(v) / LEVELS))
        .collect();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = pixel[3];
        if alpha == 0 || alpha == OPAQUE {
            continue;
        }
        let coverage = f32::from(alpha) / LEVELS;
        for channel in &mut pixel[..3] {
            let premultiplied = (f32::from(*channel) * coverage).round();
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "rounded within 0..=255"
            )]
            let index = premultiplied as usize;
            let straight = (decoded[index] / coverage).min(1.0);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "rounded within 0..=255"
            )]
            let encoded = (linear_to_srgb(straight) * LEVELS).round() as u8;
            *channel = encoded;
        }
    }
}

use half::f16;

use crate::srgb::linear_to_srgb;
use crate::unit_to_byte::unit_to_byte;

/// sRGB-encoded RGBA8 of linear RGBA half floats; light above SDR white clips.
pub fn half_to_rgba(half: &[u8]) -> Vec<u8> {
    let (channels, _) = half.as_chunks::<2>();
    channels
        .chunks(4)
        .flat_map(|pixel| {
            let value = |i: usize| f16::from_le_bytes(pixel[i]).to_f32();
            [
                linear_to_srgb(value(0)),
                linear_to_srgb(value(1)),
                linear_to_srgb(value(2)),
                value(3),
            ]
            .map(unit_to_byte)
        })
        .collect()
}

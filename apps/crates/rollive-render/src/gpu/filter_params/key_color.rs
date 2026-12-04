use rollive_scene::KeyColor;

use super::packed_color::encoded_rgb;

/// Key settings are stored in thousandths.
pub const PER_MILLE: f32 = 1000.0;

/// The sRGB-encoded colour a key filter removes; each filter has its own `blue`.
pub fn key_rgb(color: KeyColor, blue: [f32; 3]) -> [f32; 3] {
    match color {
        KeyColor::Green => [0.0, 1.0, 0.0],
        KeyColor::Blue => blue,
        KeyColor::Red => [1.0, 0.0, 0.0],
        KeyColor::Magenta => [1.0, 0.0, 1.0],
        KeyColor::Custom(rgba) => encoded_rgb(rgba),
    }
}

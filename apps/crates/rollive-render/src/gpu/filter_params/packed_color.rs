use rollive_media::srgb_to_linear;

/// Largest value of one 8-bit channel.
pub const CHANNEL_MAX: f32 = 255.0;

/// The sRGB-encoded channels of a packed `0xRRGGBBAA` colour, 0…1.
pub fn encoded_rgb(rgba: u32) -> [f32; 3] {
    let [r, g, b, _] = rgba.to_be_bytes();
    [r, g, b].map(|c| f32::from(c) / CHANNEL_MAX)
}

/// The linear-light channels of a packed `0xRRGGBBAA` colour.
pub fn linear_rgb(rgba: u32) -> [f32; 3] {
    encoded_rgb(rgba).map(srgb_to_linear)
}

// Textures are sRGB, so samples arrive in linear light with straight alpha.
fn linear_to_srgb_channel(u: f32) -> f32 {
    return select(1.055 * pow(u, 1.0 / 2.4) - 0.055, 12.92 * u, u <= 0.0031308);
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_channel(c.r),
        linear_to_srgb_channel(c.g),
        linear_to_srgb_channel(c.b),
    );
}

fn luma_709(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

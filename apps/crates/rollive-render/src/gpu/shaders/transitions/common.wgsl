// Inputs of every transition; `a` leaves, `b` enters, `c` is the luma image or the matte.
struct Params {
    values: vec4<f32>,
    color: vec4<f32>,
    region: vec4<f32>,
};

@group(0) @binding(0) var tex_a: texture_2d<f32>;
@group(0) @binding(1) var tex_b: texture_2d<f32>;
@group(0) @binding(2) var tex_c: texture_2d<f32>;
@group(0) @binding(3) var clamped: sampler;
@group(0) @binding(4) var<uniform> params: Params;

fn sample_a(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(tex_a, clamped, uv, 0.0);
}

fn sample_b(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(tex_b, clamped, uv, 0.0);
}

fn sample_c(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(tex_c, clamped, uv, 0.0);
}

fn outside(uv: vec2<f32>) -> bool {
    return any(uv != clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)));
}

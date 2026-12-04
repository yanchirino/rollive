@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var clamped: sampler;

fn sample_source(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(source, clamped, uv, 0.0);
}

fn inside(uv: vec2<f32>) -> bool {
    return all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0));
}

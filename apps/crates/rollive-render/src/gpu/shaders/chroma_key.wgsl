struct Params {
    cb: vec4<f32>,
    cr: vec4<f32>,
    key: vec4<f32>,
    settings: vec4<f32>,
    adjust: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

fn chroma_distance(encoded: vec3<f32>) -> f32 {
    let cb = dot(encoded, params.cb.xyz) + params.cb.w;
    let cr = dot(encoded, params.cr.xyz) + params.cr.w;
    return distance(params.key.xy, vec2<f32>(cb, cr));
}

fn distance_at(uv: vec2<f32>) -> f32 {
    return chroma_distance(linear_to_srgb(sample_source(uv).rgb));
}

// Box filter over four diagonal half-texel taps, weighted twice, plus the centre.
fn filtered_distance(rgb: vec3<f32>, uv: vec2<f32>) -> f32 {
    let texel = params.key.zw;
    let a = vec2<f32>(texel.x, texel.y * 0.5);
    let b = vec2<f32>(texel.x * 0.5, -texel.y);
    let around = distance_at(uv - a) + distance_at(uv + a) + distance_at(uv - b)
        + distance_at(uv + b);
    return (around * 2.0 + chroma_distance(linear_to_srgb(rgb))) / 9.0;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var c = sample_source(in.uv);
    let base = filtered_distance(c.rgb, in.uv) - params.settings.x;
    let mask = pow(saturate(base / max(params.settings.y, 1e-6)), 1.5);
    let spill = pow(saturate(base / max(params.settings.z, 1e-6)), 1.5);
    c.a *= params.adjust.x * mask;
    c = vec4<f32>(mix(vec3<f32>(luma_709(c.rgb)), c.rgb, spill), c.a);
    return key_adjust(c, params.adjust);
}

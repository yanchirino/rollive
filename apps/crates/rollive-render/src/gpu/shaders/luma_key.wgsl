struct Params {
    range: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

// A ramp of zero width is a hard edge that keeps the edge value itself.
fn rise(low: f32, width: f32, y: f32) -> f32 {
    let ramp = smoothstep(low, low + width, y);
    return select(ramp, select(0.0, 1.0, y >= low), width <= 0.0);
}

fn fall(high: f32, width: f32, y: f32) -> f32 {
    let ramp = 1.0 - smoothstep(high - width, high, y);
    return select(ramp, select(0.0, 1.0, y <= high), width <= 0.0);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let c = sample_source(in.uv);
    let y = luma_709(c.rgb);
    let keep = rise(params.range.z, params.range.w, y) * fall(params.range.x, params.range.y, y);
    return vec4<f32>(c.rgb, c.a * keep);
}

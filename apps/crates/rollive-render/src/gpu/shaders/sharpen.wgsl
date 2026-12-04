struct Params {
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let t = params.settings.xy;
    let e = sample_source(in.uv);
    let b = sample_source(in.uv + vec2<f32>(0.0, -t.y));
    let d = sample_source(in.uv + vec2<f32>(-t.x, 0.0));
    let f = sample_source(in.uv + vec2<f32>(t.x, 0.0));
    let h = sample_source(in.uv + vec2<f32>(0.0, t.y));
    let corners = sample_source(in.uv - t) + sample_source(in.uv + t)
        + sample_source(in.uv + vec2<f32>(t.x, -t.y)) + sample_source(in.uv + vec2<f32>(-t.x, t.y));
    let laplacian = 8.0 * e - (b + d + f + h + corners);
    // Only pixels with differing neighbours along a full row or column are edges worth sharpening.
    let edge = (distance(e, f) != 0.0 && distance(e, d) != 0.0)
        || (distance(e, b) != 0.0 && distance(e, h) != 0.0);
    return select(e, saturate(e + laplacian * params.settings.z), edge);
}

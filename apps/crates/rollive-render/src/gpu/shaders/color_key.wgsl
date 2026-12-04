struct Params {
    key: vec4<f32>,
    settings: vec4<f32>,
    adjust: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var c = sample_source(in.uv);
    let gap = distance(params.key.rgb, linear_to_srgb(c.rgb)) - params.settings.x;
    c.a *= params.adjust.x * saturate(max(gap, 0.0) / max(params.settings.y, 1e-6));
    return key_adjust(c, params.adjust);
}

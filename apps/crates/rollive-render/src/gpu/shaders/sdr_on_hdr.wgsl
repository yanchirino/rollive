struct Params {
    // Gamma (0 sRGB, 1 power), multiplier, power.
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let c = sample_source(in.uv);
    var rgb = c.rgb;
    if u32(params.settings.x) == 1u {
        rgb = pow(linear_to_srgb(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0))), vec3<f32>(params.settings.z));
    }
    return vec4<f32>(rgb * params.settings.y, c.a);
}

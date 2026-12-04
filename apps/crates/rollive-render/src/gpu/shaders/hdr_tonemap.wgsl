struct Params {
    // Mode (0 Reinhard, 1 HDR max RGB, 2 SDR max RGB), multiplier, input and output maxima.
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let c = sample_source(in.uv);
    let mode = u32(params.settings.x);
    let multiplier = params.settings.y;
    var rgb = rec709_to_rec2020(c.rgb * multiplier);
    if mode == 0u {
        rgb = rec2020_to_rec709(reinhard(rgb));
    } else {
        rgb = rec2020_to_rec709(max_rgb_eetf(rgb, params.settings.z, params.settings.w));
        if mode == 1u {
            rgb = rgb / multiplier;
        } else {
            rgb = rgb * (10000.0 / params.settings.w);
            rgb = srgb_to_linear(pow(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.4)));
        }
    }
    return vec4<f32>(rgb, c.a);
}

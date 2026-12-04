struct Params {
    scale: vec4<f32>,
    offset: vec4<f32>,
    domain_min: vec4<f32>,
    domain_max: vec4<f32>,
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;
@group(0) @binding(3) var table_3d: texture_3d<f32>;
@group(0) @binding(4) var table_1d: texture_2d<f32>;

fn in_domain(v: vec3<f32>) -> vec3<bool> {
    return (v >= params.domain_min.xyz) & (v <= params.domain_max.xyz);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let c = sample_source(in.uv);
    let passthrough = params.settings.y > 0.5;
    let rgb = select(c.rgb, c.rgb * c.a, passthrough);
    let encoded = linear_to_srgb(rgb);
    let coord = encoded * params.scale.xyz + params.offset.xyz;
    let amount = params.settings.x;
    var graded = rgb;
    if params.settings.z > 0.5 {
        let looked = vec3<f32>(
            textureSampleLevel(table_1d, clamped, vec2<f32>(coord.r, 0.5), 0.0).r,
            textureSampleLevel(table_1d, clamped, vec2<f32>(coord.g, 0.5), 0.0).g,
            textureSampleLevel(table_1d, clamped, vec2<f32>(coord.b, 0.5), 0.0).b,
        );
        graded = select(rgb, mix(rgb, looked, amount), in_domain(encoded));
    } else if all(in_domain(encoded)) {
        graded = mix(rgb, textureSampleLevel(table_3d, clamped, coord, 0.0).rgb, amount);
    }
    if passthrough && c.a > 0.0 {
        graded /= c.a;
    }
    return vec4<f32>(graded, c.a);
}

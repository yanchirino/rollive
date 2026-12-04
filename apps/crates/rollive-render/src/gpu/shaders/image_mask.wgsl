struct Params {
    color: vec4<f32>,
    map: vec4<f32>,
    mode: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;
@group(0) @binding(5) var image: texture_2d<f32>;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    var c = sample_source(in.uv) * params.color;
    let m = textureSampleLevel(image, clamped, in.uv * params.map.xy + params.map.zw, 0.0);
    switch u32(params.mode.x) {
        case 0u: { c.a *= (m.r + m.g + m.b) / 3.0; }
        case 1u: { c.a *= m.a; }
        case 2u: { c = vec4<f32>(saturate(c.rgb * m.rgb), c.a); }
        case 3u: { c = vec4<f32>(saturate(c.rgb + m.rgb), c.a); }
        default: { c = vec4<f32>(saturate(c.rgb - m.rgb), c.a); }
    }
    return c;
}

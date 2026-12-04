struct Params {
    matrix: array<vec4<f32>, 3>,
    mode: vec4<f32>,
    quant: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

fn signal(rgb: vec3<f32>) -> vec3<f32> {
    let transfer = u32(params.mode.y);
    let nits = rgb * params.mode.z;
    switch transfer {
        case 1u: { return linear_to_srgb(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0))); }
        case 2u: { return linear_to_pq(rec709_to_rec2020(nits)); }
        case 3u: { return linear_to_hlg(rec709_to_rec2020(nits), params.mode.w); }
        default: { return clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)); }
    }
}

fn quantize(v: f32) -> u32 {
    return u32(floor(clamp(v, 0.0, 1.0) * params.quant.z + 0.5)) * u32(params.quant.w);
}

fn row(i: u32, rgb: vec3<f32>) -> u32 {
    let m = params.matrix[i];
    return quantize(dot(m.xyz, rgb) + m.w);
}

@fragment
fn fs_plane(in: VertexOut) -> @location(0) vec4<u32> {
    let sub = vec2<i32>(params.quant.xy);
    let origin = vec2<i32>(floor(in.position.xy)) * sub;
    let last = vec2<i32>(textureDimensions(source)) - 1;
    var sum = vec3<f32>(0.0);
    for (var y = 0; y < sub.y; y++) {
        for (var x = 0; x < sub.x; x++) {
            sum += textureLoad(source, min(origin + vec2<i32>(x, y), last), 0).rgb;
        }
    }
    let rgb = signal(sum / f32(sub.x * sub.y));
    switch u32(params.mode.x) {
        case 0u: { return vec4<u32>(row(0u, rgb), 0u, 0u, 0u); }
        case 1u: { return vec4<u32>(row(1u, rgb), row(2u, rgb), 0u, 0u); }
        case 2u: { return vec4<u32>(row(1u, rgb), 0u, 0u, 0u); }
        case 3u: { return vec4<u32>(row(2u, rgb), 0u, 0u, 0u); }
        default: {
            return vec4<u32>(quantize(rgb.b), quantize(rgb.g), quantize(rgb.r), 255u);
        }
    }
}

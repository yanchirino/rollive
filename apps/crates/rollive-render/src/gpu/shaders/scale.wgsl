struct Params {
    input: vec4<f32>,
    output: vec4<f32>,
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    switch u32(params.settings.x) {
        case 0u: { return point_sample(in.uv); }
        case 1u: { return sample_source(in.uv); }
        case 2u: { return bicubic(in.uv); }
        case 3u: { return lanczos(in.uv); }
        case 4u: { return area(in.uv); }
        default: { return low_res(in.uv); }
    }
}

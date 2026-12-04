struct Params {
    map: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let at = in.uv * params.map.xy + params.map.zw;
    if !inside(at) {
        return vec4<f32>(0.0);
    }
    return sample_source(at);
}

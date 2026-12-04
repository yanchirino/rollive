struct Params {
    map: vec4<f32>,
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;
@group(0) @binding(6) var wrapping: sampler;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let at = in.uv * params.map.xy + params.map.zw;
    if params.settings.x > 0.5 {
        return textureSampleLevel(source, wrapping, at, 0.0);
    }
    if !inside(at) {
        return vec4<f32>(0.0);
    }
    return sample_source(at);
}

struct Params {
    matrix: mat4x4<f32>,
    gamma: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let c = sample_source(in.uv);
    let rgb = pow(max(c.rgb, vec3<f32>(0.0)), vec3<f32>(params.gamma.x));
    return params.matrix * vec4<f32>(rgb, c.a);
}

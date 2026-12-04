// values.x: how far the fade is.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return mix(sample_a(in.uv), sample_b(in.uv), params.values.x);
}

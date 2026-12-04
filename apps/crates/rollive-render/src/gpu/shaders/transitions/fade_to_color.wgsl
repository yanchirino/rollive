// values.x: how much of the colour covers `a`, the scene shown on this side of the switch point.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return mix(sample_a(in.uv), params.color, params.values.x);
}

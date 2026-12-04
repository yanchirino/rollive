// values.xy: how far `a` has moved out, values.zw: how far `b` still has to move in.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let a_uv = in.uv + params.values.xy;
    if outside(a_uv) {
        return sample_b(in.uv - params.values.zw);
    }
    return sample_a(a_uv);
}

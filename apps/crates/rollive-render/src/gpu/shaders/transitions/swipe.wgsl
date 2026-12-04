// values.xy: how far `a` has moved; where it has moved away `b` shows, unmoved.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let moved = in.uv + params.values.xy;
    if outside(moved) {
        return sample_b(in.uv);
    }
    return sample_a(moved);
}

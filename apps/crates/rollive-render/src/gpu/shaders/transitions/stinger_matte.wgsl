// values.x: 1 to invert the matte; region: where the matte sits in `c`, as offset and size.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let matte = sample_c(params.region.xy + in.uv * params.region.zw);
    var luma = luma_709(matte.rgb);
    if params.values.x > 0.5 {
        luma = 1.0 - luma;
    }
    return mix(sample_a(in.uv), sample_b(in.uv), luma);
}

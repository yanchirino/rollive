// values.x: progress, values.y: softness, values.z: 1 to invert the luma picture in `c`.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let softness = params.values.y;
    var luma = sample_c(in.uv).x;
    if params.values.z > 0.5 {
        luma = 1.0 - luma;
    }
    let time = mix(0.0, 1.0 + softness, params.values.x);
    if luma <= time - softness {
        return sample_b(in.uv);
    }
    if luma >= time {
        return sample_a(in.uv);
    }
    return mix(sample_a(in.uv), sample_b(in.uv), (time - luma) / softness);
}

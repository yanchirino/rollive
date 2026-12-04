@group(0) @binding(0) var plane0: texture_2d<f32>;
@group(0) @binding(1) var plane1: texture_2d<f32>;
@group(0) @binding(2) var chroma_sampler: sampler;
@group(0) @binding(3) var<uniform> ycbcr_to_rgb: array<vec4<f32>, 3>;

@fragment
fn fs_packed(in: VertexOut) -> @location(0) vec4<f32> {
    return textureLoad(plane0, vec2<i32>(in.position.xy), 0);
}

@fragment
fn fs_nv12(in: VertexOut) -> @location(0) vec4<f32> {
    let luma = textureLoad(plane0, vec2<i32>(in.position.xy), 0).r;
    let ycbcr = vec4<f32>(luma, textureSample(plane1, chroma_sampler, in.uv).rg, 1.0);
    let rgb = vec3<f32>(
        dot(ycbcr_to_rgb[0], ycbcr),
        dot(ycbcr_to_rgb[1], ycbcr),
        dot(ycbcr_to_rgb[2], ycbcr),
    );
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

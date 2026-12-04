struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
    @location(2) @interpolate(flat) premultiplied: f32,
    @location(3) @interpolate(flat) texels: vec4<f32>,
    @location(4) @interpolate(flat) kernel: f32,
};

struct Params {
    input: vec4<f32>,
    output: vec4<f32>,
    settings: vec4<f32>,
};

// Filled per fragment so the shared kernels read the quad's texture like the scale filter does.
var<private> params: Params;

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) alpha: f32,
    @location(3) premultiplied: f32,
    @location(4) texels: vec4<f32>,
    @location(5) kernel: f32,
) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.uv = uv;
    out.alpha = alpha;
    out.premultiplied = premultiplied;
    out.texels = texels;
    out.kernel = kernel;
    return out;
}

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;

fn sample_source(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(source, source_sampler, uv, 0.0);
}

const MIN_TEXEL_STEP: f32 = 1e-6;

// Colour leaves premultiplied, which every blend state expects.
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let step = max(abs(vec2<f32>(dpdx(in.uv.x), dpdy(in.uv.y))), vec2<f32>(MIN_TEXEL_STEP));
    params.input = in.texels;
    params.output = vec4<f32>(step, 0.0, 0.0);
    params.settings = vec4<f32>(in.kernel, 1.0, 0.0, 0.0);
    var color: vec4<f32>;
    switch u32(in.kernel) {
        case 0u: { color = point_sample(in.uv); }
        case 2u: { color = bicubic(in.uv); }
        case 3u: { color = lanczos(in.uv); }
        case 4u: { color = area(in.uv); }
        case 5u: { color = low_res(in.uv); }
        default: { color = sample_source(in.uv); }
    }
    if in.premultiplied > 0.5 {
        return color * in.alpha;
    }
    let alpha = color.a * in.alpha;
    return vec4<f32>(color.rgb * alpha, alpha);
}

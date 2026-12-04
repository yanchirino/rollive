// Resampling kernels shared by the scale filter and the item quad; both declare `params`
// with the input size and reciprocal, the output texel size and the undistort factor.
const PI: f32 = 3.141592654;
// Larger area downscales are clamped to this many taps per axis.
const MAX_AREA_TAPS: i32 = 64;

// Pulls the edges in so a changed aspect stretches the sides and leaves the centre undeformed.
fn undistort(u: f32) -> f32 {
    let x = (u - 0.5) * 2.0;
    let a = params.settings.y;
    return ((1.0 - a) * x * x * x * x * x + a * x) * 0.5 + 0.5;
}

fn tap(uv: vec2<f32>) -> vec4<f32> {
    return sample_source(vec2<f32>(undistort(uv.x), uv.y));
}

fn point_sample(uv: vec2<f32>) -> vec4<f32> {
    let last = vec2<i32>(params.input.xy) - 1;
    let at = clamp(vec2<i32>(floor(uv * params.input.xy)), vec2<i32>(0), last);
    return textureLoad(source, at, 0);
}

// Cubic with B = 0, C = 0.75, sharper than Catmull-Rom.
fn cubic_weights(x: f32) -> vec4<f32> {
    return vec4<f32>(
        ((-0.75 * x + 1.5) * x - 0.75) * x,
        (1.25 * x - 2.25) * x * x + 1.0,
        ((-1.25 * x + 1.5) * x + 0.75) * x,
        (0.75 * x - 0.75) * x * x,
    );
}

fn bicubic(uv: vec2<f32>) -> vec4<f32> {
    let pos = uv * params.input.xy;
    let first = floor(pos - 0.5) + 0.5;
    let f = pos - first;
    let rows = cubic_weights(f.x);
    let cols = cubic_weights(f.y);
    var total = vec4<f32>(0.0);
    for (var j = 0; j < 4; j++) {
        var line = vec4<f32>(0.0);
        for (var i = 0; i < 4; i++) {
            let at = (first + vec2<f32>(f32(i - 1), f32(j - 1))) * params.input.zw;
            line += tap(at) * rows[i];
        }
        total += line * cols[j];
    }
    return total;
}

fn lanczos_weight(x: f32) -> f32 {
    if abs(x) < 1e-5 {
        return 1.0;
    }
    let x_pi = x * PI;
    return 3.0 * sin(x_pi) * sin(x_pi / 3.0) / (x_pi * x_pi);
}

fn lanczos_weights(f_neg: f32) -> array<f32, 6> {
    var w: array<f32, 6>;
    var sum = 0.0;
    for (var i = 0; i < 6; i++) {
        w[i] = lanczos_weight(f_neg + f32(i - 2));
        sum += w[i];
    }
    for (var i = 0; i < 6; i++) {
        w[i] /= sum;
    }
    return w;
}

fn lanczos(uv: vec2<f32>) -> vec4<f32> {
    let pos = uv * params.input.xy;
    let centre = floor(pos - 0.5) + 0.5;
    let f_neg = centre - pos;
    var rows = lanczos_weights(f_neg.x);
    var cols = lanczos_weights(f_neg.y);
    var total = vec4<f32>(0.0);
    for (var j = 0; j < 6; j++) {
        var line = vec4<f32>(0.0);
        for (var i = 0; i < 6; i++) {
            let at = (centre + vec2<f32>(f32(i - 2), f32(j - 2))) * params.input.zw;
            line += tap(at) * rows[i];
        }
        total += line * cols[j];
    }
    return total;
}

// Every source pixel the output pixel covers, weighted by the covered area.
fn area(uv: vec2<f32>) -> vec4<f32> {
    let delta = params.output.xy;
    let uv_min = uv - 0.5 * delta;
    let begin = floor(uv_min * params.input.xy);
    let end = ceil((uv_min + delta) * params.input.xy);
    let target_pos = uv / delta;
    let scale = params.input.zw / delta;
    let last = vec2<i32>(params.input.xy) - 1;
    let count = min(vec2<i32>(end - begin), vec2<i32>(MAX_AREA_TAPS));
    var total = vec4<f32>(0.0);
    for (var j = 0; j < count.y; j++) {
        let y = begin.y + f32(j);
        let height = min(y * scale.y + scale.y, target_pos.y + 0.5)
            - max(y * scale.y, target_pos.y - 0.5);
        for (var i = 0; i < count.x; i++) {
            let x = begin.x + f32(i);
            let width = min(x * scale.x + scale.x, target_pos.x + 0.5)
                - max(x * scale.x, target_pos.x - 0.5);
            let at = clamp(vec2<i32>(i32(x), i32(y)), vec2<i32>(0), last);
            total += width * height * textureLoad(source, at, 0);
        }
    }
    return total;
}

// Eight bilinear taps spread over the output pixel, for downscales past half size.
fn low_res(uv: vec2<f32>) -> vec4<f32> {
    let s = params.output.xy;
    var total = sample_source(uv + vec2<f32>(0.0625 * s.x, -0.1875 * s.y));
    total += sample_source(uv + vec2<f32>(-0.0625 * s.x, 0.1875 * s.y));
    total += sample_source(uv + vec2<f32>(0.3125 * s.x, 0.0625 * s.y));
    total += sample_source(uv + vec2<f32>(-0.1875 * s.x, -0.3125 * s.y));
    total += sample_source(uv + vec2<f32>(-0.3125 * s.x, 0.3125 * s.y));
    total += sample_source(uv + vec2<f32>(-0.4375 * s.x, -0.0625 * s.y));
    total += sample_source(uv + vec2<f32>(0.1875 * s.x, 0.4375 * s.y));
    total += sample_source(uv + vec2<f32>(0.4375 * s.x, -0.4375 * s.y));
    return total * 0.125;
}

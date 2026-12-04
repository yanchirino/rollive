struct Params {
    // Picture size in `xy`.
    dimensions: vec4<f32>,
    // Mode, field order (1 when the top field comes first) and whether the second field shows.
    settings: vec4<f32>,
};

@group(0) @binding(2) var<uniform> params: Params;
@group(0) @binding(5) var previous_image: texture_2d<f32>;

fn clamp_texel(texel: vec2<i32>) -> vec2<i32> {
    return clamp(texel, vec2<i32>(0), vec2<i32>(params.dimensions.xy) - 1);
}

fn load_at_image(texel: vec2<i32>, x: i32, y: i32) -> vec4<f32> {
    return textureLoad(source, clamp_texel(texel + vec2<i32>(x, y)), 0);
}

fn load_at_prev(texel: vec2<i32>, x: i32, y: i32) -> vec4<f32> {
    return textureLoad(previous_image, clamp_texel(texel + vec2<i32>(x, y)), 0);
}

fn load_at(texel: vec2<i32>, x: i32, y: i32, field: i32) -> vec4<f32> {
    if field == 0 {
        return load_at_image(texel, x, y);
    }
    return load_at_prev(texel, x, y);
}

fn frame2() -> bool {
    return params.settings.z > 0.5;
}

fn yadif_score(texel: vec2<i32>, level: i32, field: i32) -> vec4<f32> {
    return abs(load_at(texel, -1 + level, 1, field) - load_at(texel, -1 - level, -1, field))
        + abs(load_at(texel, level, 1, field) - load_at(texel, -level, -1, field))
        + abs(load_at(texel, 1 + level, 1, field) - load_at(texel, 1 - level, -1, field));
}

fn yadif_pred(texel: vec2<i32>, level: i32, field: i32) -> vec4<f32> {
    return (load_at(texel, level, -1, field) + load_at(texel, -level, 1, field)) / 2.0;
}

fn yadif_avg(texel: vec2<i32>, x: i32, y: i32) -> vec4<f32> {
    return (load_at_prev(texel, x, y) + load_at_image(texel, x, y)) / 2.0;
}

struct Spatial {
    score: vec4<f32>,
    pred: vec4<f32>,
};

// Per channel: a better score at `level` replaces the prediction, and only then is twice the
// level tried.
fn yadif_check(texel: vec2<i32>, level: i32, field: i32, best: Spatial) -> Spatial {
    var out = best;
    let near = yadif_score(texel, level, field);
    let near_wins = near < out.score;
    out.score = select(out.score, near, near_wins);
    out.pred = select(out.pred, yadif_pred(texel, level, field), near_wins);
    let far = yadif_score(texel, level * 2, field);
    let far_wins = near_wins & (far < out.score);
    out.score = select(out.score, far, far_wins);
    out.pred = select(out.pred, yadif_pred(texel, level * 2, field), far_wins);
    return out;
}

fn texel_at_yadif(texel: vec2<i32>, field: i32) -> vec4<f32> {
    if (texel.y % 2) == field {
        return load_at(texel, 0, 0, field);
    }
    let c = load_at(texel, 0, 1, field);
    let d = yadif_avg(texel, 0, 0);
    let e = load_at(texel, 0, -1, field);
    let temporal_diff0 = abs(load_at_prev(texel, 0, 0) - load_at_image(texel, 0, 0)) / 2.0;
    let temporal_diff1 = (abs(load_at_prev(texel, 0, 1) - c) + abs(load_at_prev(texel, 0, -1) - e))
        / 2.0;
    let temporal_diff2 = (abs(load_at_image(texel, 0, 1) - c)
        + abs(load_at_image(texel, 0, -1) - e)) / 2.0;
    var diff = max(temporal_diff0, max(temporal_diff1, temporal_diff2));
    var spatial: Spatial;
    spatial.pred = (c + e) / 2.0;
    spatial.score = abs(load_at(texel, -1, 1, field) - load_at(texel, -1, -1, field)) + abs(c - e)
        + abs(load_at(texel, 1, 1, field) - load_at(texel, 1, -1, field)) - 1.0;
    spatial = yadif_check(texel, -1, field, spatial);
    spatial = yadif_check(texel, 1, field, spatial);
    let b = yadif_avg(texel, 0, 2);
    let f = yadif_avg(texel, 0, -2);
    let max_ = max(d - e, max(d - c, min(b - c, f - e)));
    let min_ = min(d - e, min(d - c, max(b - c, f - e)));
    diff = max(diff, max(min_, -max_));
    return clamp(spatial.pred, d - diff, d + diff);
}

fn texel_at_discard(texel: vec2<i32>, field: i32) -> vec4<f32> {
    let even = vec2<i32>(texel.x, texel.y / 2 * 2);
    return load_at_image(even, 0, field);
}

fn texel_at_blend(texel: vec2<i32>) -> vec4<f32> {
    return (load_at_image(texel, 0, 0) + load_at_image(texel, 0, 1)) / 2.0;
}

fn texel_at_blend_2x(texel: vec2<i32>) -> vec4<f32> {
    if !frame2() {
        return (load_at_image(texel, 0, 0) + load_at_prev(texel, 0, 1)) / 2.0;
    }
    return texel_at_blend(texel);
}

fn texel_at_linear(texel: vec2<i32>, field: i32) -> vec4<f32> {
    if (texel.y % 2) == field {
        return load_at_image(texel, 0, 0);
    }
    return (load_at_image(texel, 0, -1) + load_at_image(texel, 0, 1)) / 2.0;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(in.uv * params.dimensions.xy);
    let field = i32(params.settings.y);
    let flipped = 1 - field;
    switch u32(params.settings.x) {
        case 0u: { return texel_at_discard(texel, field); }
        case 1u: { return texel_at_discard(texel, select(flipped, field, frame2())); }
        case 2u: { return texel_at_blend(texel); }
        case 3u: { return texel_at_blend_2x(texel); }
        case 4u: { return texel_at_linear(texel, field); }
        case 5u: { return texel_at_linear(texel, select(flipped, field, frame2())); }
        case 6u: { return texel_at_yadif(texel, field); }
        default: { return texel_at_yadif(texel, select(field, flipped, frame2())); }
    }
}

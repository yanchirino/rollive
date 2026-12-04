// Transfer functions and gamut conversions for HDR pictures; linear values are in nits / 10000
// for the PQ helpers.
fn srgb_to_linear_channel(u: f32) -> f32 {
    return select(pow((u + 0.055) / 1.055, 2.4), u / 12.92, u <= 0.04045);
}

fn srgb_to_linear(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(srgb_to_linear_channel(v.r), srgb_to_linear_channel(v.g),
        srgb_to_linear_channel(v.b));
}

fn rec709_to_rec2020(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        dot(v, vec3<f32>(0.62740389593469903, 0.32928303837788370, 0.043313065687417225)),
        dot(v, vec3<f32>(0.069097289358232075, 0.91954039507545871, 0.011362315566309178)),
        dot(v, vec3<f32>(0.016391438875150280, 0.088013307877225749, 0.89559525324762401)),
    );
}

fn rec2020_to_rec709(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        dot(v, vec3<f32>(1.6604910021084345, -0.58764113878854951, -0.072849863319884883)),
        dot(v, vec3<f32>(-0.12455047452159074, 1.1328998971259603, -0.0083494226043694768)),
        dot(v, vec3<f32>(-0.018150763354905303, -0.10057889800800739, 1.1187296613629127)),
    );
}

fn reinhard(c: vec3<f32>) -> vec3<f32> {
    var rgb = clamp(c / (c + vec3<f32>(1.0)), vec3<f32>(0.0), vec3<f32>(1.0));
    rgb = pow(rgb, vec3<f32>(1.0 / 2.4));
    return srgb_to_linear(rgb);
}

fn linear_to_pq_channel(x: f32) -> f32 {
    let c = pow(abs(x), 0.1593017578);
    return pow((0.8359375 + 18.8515625 * c) / (1.0 + 18.6875 * c), 78.84375);
}

fn linear_to_pq(v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(linear_to_pq_channel(v.r), linear_to_pq_channel(v.g),
        linear_to_pq_channel(v.b));
}

fn pq_to_linear_channel(u: f32) -> f32 {
    let c = pow(abs(u), 1.0 / 78.84375);
    return pow(abs(max(c - 0.8359375, 0.0) / (18.8515625 - 18.6875 * c)), 1.0 / 0.1593017578);
}

// BT.2390 roll-off of a PQ value from a `lw`-nit master to a `lmax`-nit display.
fn eetf_0_lmax(max_pq: f32, lw: f32, lmax: f32) -> f32 {
    let lw_pq = linear_to_pq_channel(lw / 10000.0);
    let e1 = clamp(max_pq / lw_pq, 0.0, 1.0);
    let max_lum = linear_to_pq_channel(lmax / 10000.0) / lw_pq;
    let ks = 1.5 * max_lum - 0.5;
    var e2 = e1;
    if e1 > ks {
        let t = (e1 - ks) / (1.0 - ks);
        let t2 = t * t;
        let t3 = t2 * t;
        e2 = (2.0 * t3 - 3.0 * t2 + 1.0) * ks + (t3 - 2.0 * t2 + t) * (1.0 - ks)
            + (-2.0 * t3 + 3.0 * t2) * max_lum;
    }
    return e2 * lw_pq;
}

fn max_rgb_eetf(rgb: vec3<f32>, lw: f32, lmax: f32) -> vec3<f32> {
    let max1 = max(max(rgb.r, rgb.g), rgb.b);
    let max2 = pq_to_linear_channel(eetf_0_lmax(linear_to_pq_channel(max1), lw, lmax));
    return rgb * (max2 / max(6.10352e-5, max1));
}

fn linear_to_hlg_channel(u: f32) -> f32 {
    let m = 0.17883277 * log(2.0);
    return select(log2(12.0 * u - 0.28466892) * m + 0.55991073, sqrt(3.0 * u), u <= 1.0 / 12.0);
}

fn linear_to_hlg(c: vec3<f32>, lw: f32) -> vec3<f32> {
    var rgb = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    if lw > 1000.0 {
        rgb = max_rgb_eetf(rgb, lw, 1000.0) * (10000.0 / lw);
    } else {
        rgb = rgb * 10.0;
    }
    let yd = max(6.10352e-5, dot(rgb, vec3<f32>(0.2627, 0.678, 0.0593)));
    rgb = rgb * pow(yd, -1.0 / 6.0);
    return vec3<f32>(linear_to_hlg_channel(rgb.r), linear_to_hlg_channel(rgb.g),
        linear_to_hlg_channel(rgb.b));
}

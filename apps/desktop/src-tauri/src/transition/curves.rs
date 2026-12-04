/// 0 below `min`, 1 above `max`, an S-curve between; an empty range counts as reached.
pub fn smoothstep(min: f32, max: f32, x: f32) -> f32 {
    let x = (x - min) / (max - min);
    let x = if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };
    x * x * (3.0 - 2.0 * x)
}

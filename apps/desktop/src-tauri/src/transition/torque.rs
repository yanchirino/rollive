const SETTLED: f32 = 1e-4;

/// `value` moved toward `target` over `seconds`, at `torque` times the distance left per second
/// but never slower than `min_speed`, without passing the target.
pub fn torque(value: f32, target: f32, torque: f32, min_speed: f32, seconds: f32) -> f32 {
    if (target - value).abs() <= SETTLED {
        return target;
    }
    let speed = (target - value) * torque;
    if speed > 0.0 {
        (value + speed.max(min_speed) * seconds).min(target)
    } else {
        (value + speed.min(-min_speed) * seconds).max(target)
    }
}

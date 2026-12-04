use crate::fade_to_color_settings::SWITCH_POINT_MAX;

/// A switch point in percent as a fraction of the transition.
#[allow(clippy::cast_precision_loss, reason = "at most 100")]
pub fn switch_fraction(percent: u32) -> f32 {
    percent.min(SWITCH_POINT_MAX) as f32 / SWITCH_POINT_MAX as f32
}

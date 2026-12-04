use crate::units::OPAQUE;

/// The nearest 8-bit level of a 0…1 fraction; values outside clip.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to the byte range first"
)]
pub fn unit_to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * f32::from(OPAQUE)).round() as u8
}

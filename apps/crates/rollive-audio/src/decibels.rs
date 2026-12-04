use rollive_media::units::MS_PER_SECOND;

/// Floor of meters and level readouts; conversions themselves reach −∞.
pub const SILENCE_DB: f32 = -60.0;
/// Detector floor well below the meters' silence, so low gate thresholds still work.
const MIN_LEVEL: f32 = 1e-9;

pub fn amplitude_to_db(amplitude: f32) -> f32 {
    if amplitude <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * amplitude.log10()
    }
}

/// Only −∞ (or a non-finite value) is silence.
pub fn db_to_amplitude(db: f32) -> f32 {
    if db.is_finite() {
        10_f32.powf(db / 20.0)
    } else {
        0.0
    }
}

/// A detector level in dB, floored so silence stays finite.
pub fn level_db(level: f32) -> f32 {
    amplitude_to_db(level.max(MIN_LEVEL))
}

/// One-pole smoothing coefficient reaching about 63 % of a step in `ms`; zero is instant.
#[allow(
    clippy::cast_precision_loss,
    reason = "sample rates and milliseconds per second are far below 2^24"
)]
pub fn coefficient(ms: f32, rate: u32) -> f32 {
    let samples = ms.max(0.0) * rate as f32 / MS_PER_SECOND as f32;
    if samples <= 0.0 {
        0.0
    } else {
        (-1.0 / samples).exp()
    }
}

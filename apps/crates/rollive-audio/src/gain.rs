use crate::decibels::db_to_amplitude;

/// The bottom of a fader stores this, standing for −∞ (saved settings cannot hold infinities).
pub const FADER_FLOOR_DB: f32 = -96.0;

/// Applies a fader in dB (and mute) in place.
pub fn apply_gain(samples: &mut [f32], db: f32, muted: bool) {
    let factor = if muted || db <= FADER_FLOOR_DB {
        0.0
    } else {
        db_to_amplitude(db)
    };
    for sample in samples {
        *sample *= factor;
    }
}

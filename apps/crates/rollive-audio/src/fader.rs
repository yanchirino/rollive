use crate::gain::FADER_FLOOR_DB;

const OFFSET_DB: f32 = 6.0;

/// Fader position 0…1 to dB on the mixer's log curve, which gives the upper range most of the
/// travel; the bottom is [`FADER_FLOOR_DB`] (silence) and the top 0 dB.
pub fn fader_to_db(position: f32) -> f32 {
    if position >= 1.0 {
        return 0.0;
    }
    if position <= 0.0 || position.is_nan() {
        return FADER_FLOOR_DB;
    }
    let span = (OFFSET_DB - FADER_FLOOR_DB) / OFFSET_DB;
    OFFSET_DB - (OFFSET_DB - FADER_FLOOR_DB) * span.powf(-position)
}

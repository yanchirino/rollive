use ffmpeg_next::{ffi, format};
use rollive_media::units::MS_PER_SECOND;

/// Container duration in milliseconds; 0 when unknown (e.g. an unfinished fragmented file).
pub fn duration_ms(input: &format::context::Input) -> i64 {
    let raw = input.duration();
    if raw < 0 {
        0
    } else {
        raw.saturating_mul(MS_PER_SECOND.cast_signed()) / i64::from(ffi::AV_TIME_BASE)
    }
}

use ffmpeg_next::Rational;
use rollive_media::units::{MICROS_PER_MS, MICROS_PER_SECOND};
use rollive_scene::NORMAL_SPEED_PERCENT;

/// Where a stream timestamp lands on a timeline starting at `start_us` and running at `speed`
/// percent.
pub fn playback_ms(timestamp: Option<i64>, time_base: Rational, start_us: i64, speed: i64) -> i64 {
    let media_us = i128::from(timestamp.unwrap_or(0))
        * i128::from(MICROS_PER_SECOND)
        * i128::from(time_base.numerator())
        / i128::from(time_base.denominator().max(1));
    let from_start = media_us - i128::from(start_us);
    i64::try_from(
        from_start / i128::from(MICROS_PER_MS) * i128::from(NORMAL_SPEED_PERCENT)
            / i128::from(speed),
    )
    .unwrap_or(0)
}

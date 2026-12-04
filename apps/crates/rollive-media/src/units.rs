//! Studio-wide audio format and unit conversions, shared by every media crate.

pub const AUDIO_RATE: u32 = 48_000;
pub const STEREO: usize = 2;
pub const MS_PER_SECOND: u64 = 1000;
pub const MICROS_PER_MS: i64 = 1000;
pub const MICROS_PER_SECOND: i64 = 1_000_000;
pub const BYTES_PER_PIXEL: usize = 4;
pub const BITS_PER_BYTE: u64 = 8;
pub const OPAQUE: u8 = u8::MAX;
/// Peak luminance of the PQ transfer curve.
pub const PQ_PEAK_NITS: f32 = 10_000.0;

/// Audio frames (per channel) at the studio rate covering `ms`.
pub const fn ms_to_frames(ms: u64) -> u64 {
    ms * AUDIO_RATE as u64 / MS_PER_SECOND
}

/// Milliseconds covered by `frames` audio frames at the studio rate.
pub const fn frames_to_ms(frames: u64) -> u64 {
    frames * MS_PER_SECOND / AUDIO_RATE as u64
}

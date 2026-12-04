//! libav option names shared by the encoder families.

use rollive_setup::{CodecProfile, FrameRate};

pub const BITRATE: &str = "b";
pub const MAX_RATE: &str = "maxrate";
pub const BUFFER_SIZE: &str = "bufsize";
pub const GOP: &str = "g";
pub const B_FRAMES: &str = "bf";
pub const PRESET: &str = "preset";
pub const PROFILE: &str = "profile";
pub const TUNE: &str = "tune";
pub const CRF: &str = "crf";
pub const FLAGS: &str = "flags";
pub const GLOBAL_QUALITY: &str = "global_quality";
pub const QSCALE_FLAG: &str = "+qscale";
pub const KILO: &str = "k";
/// libav's lambda per quantizer step, which `global_quality` is expressed in.
pub const QP_TO_LAMBDA: u32 = 118;

pub fn profile(profile: CodecProfile) -> &'static str {
    match profile {
        CodecProfile::Baseline => "baseline",
        CodecProfile::Main => "main",
        CodecProfile::High => "high",
        CodecProfile::Main10 => "main10",
    }
}

pub fn kbps(value: impl std::fmt::Display) -> String {
    format!("{value}{KILO}")
}

/// Keyframe distance in frames for `seconds`; zero leaves the encoder's own default.
pub fn gop(seconds: u32, rate: FrameRate) -> Option<String> {
    let rate = rate.sanitized();
    (seconds > 0)
        .then(|| (u64::from(seconds) * u64::from(rate.num) / u64::from(rate.den)).to_string())
}

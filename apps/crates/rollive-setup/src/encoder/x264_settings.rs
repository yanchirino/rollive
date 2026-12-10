use serde::{Deserialize, Serialize};

use super::encoder_defaults::{DEFAULT_BITRATE_KBPS, DEFAULT_KEYINT_S};
use super::x264_preset::X264Preset;
use super::x264_profile::X264Profile;
use super::x264_rate_control::X264RateControl;
use super::x264_tune::X264Tune;

/// Software H.264. Ranges: bitrate and buffer 50…10 000 000 kbps, CRF 0…51, keyframe interval
/// 0…20 s (0 lets x264 choose). `options` holds extra `key=value` pairs separated by spaces.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct X264Settings {
    pub rate_control: X264RateControl,
    pub bitrate_kbps: u32,
    pub use_buffer: bool,
    pub buffer_kbps: u32,
    pub crf: u32,
    pub keyint_s: u32,
    pub preset: X264Preset,
    pub profile: X264Profile,
    pub tune: X264Tune,
    pub options: String,
}

impl Default for X264Settings {
    fn default() -> Self {
        Self {
            rate_control: X264RateControl::Cbr,
            bitrate_kbps: DEFAULT_BITRATE_KBPS,
            use_buffer: false,
            buffer_kbps: DEFAULT_BITRATE_KBPS,
            crf: 23,
            keyint_s: DEFAULT_KEYINT_S,
            preset: X264Preset::Veryfast,
            profile: X264Profile::None,
            tune: X264Tune::None,
            options: String::new(),
        }
    }
}

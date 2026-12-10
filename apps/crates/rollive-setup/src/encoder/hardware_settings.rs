use serde::{Deserialize, Serialize};

use super::codec_profile::CodecProfile;
use super::encoder_defaults::{DEFAULT_BITRATE_KBPS, DEFAULT_KEYINT_S};
use super::hardware_codec::HardwareCodec;
use super::hardware_rate_control::HardwareRateControl;

/// What every GPU encoder family exposes. Ranges: bitrates 50…300 000 kbps, CQP 1…51,
/// keyframe interval 0…10 s, B-frames 0…4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct HardwareSettings {
    pub codec: HardwareCodec,
    pub rate_control: HardwareRateControl,
    pub bitrate_kbps: u32,
    pub max_bitrate_kbps: u32,
    pub cqp: u32,
    pub keyint_s: u32,
    pub profile: CodecProfile,
    pub bframes: u32,
}

impl Default for HardwareSettings {
    fn default() -> Self {
        Self::for_codec(HardwareCodec::H264)
    }
}

impl HardwareSettings {
    pub fn for_codec(codec: HardwareCodec) -> Self {
        Self {
            codec,
            rate_control: HardwareRateControl::Cbr,
            bitrate_kbps: DEFAULT_BITRATE_KBPS,
            max_bitrate_kbps: DEFAULT_BITRATE_KBPS,
            cqp: 20,
            keyint_s: DEFAULT_KEYINT_S,
            profile: CodecProfile::for_codec(codec),
            bframes: 2,
        }
    }
}

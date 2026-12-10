use serde::{Deserialize, Serialize};

use super::codec_profile::CodecProfile;
use super::encoder_defaults::{DEFAULT_BITRATE_KBPS, DEFAULT_KEYINT_S};
use super::hardware_codec::HardwareCodec;
use super::platform_caps::constant_bit_rate_by_default;
use super::spatial_aq::SpatialAq;
use super::vt_rate_control::VtRateControl;

/// Apple VideoToolbox H.264 or HEVC. Ranges: bitrates 50…10 000 000 kbps, quality 0…100,
/// bitrate window 100…10 000 ms, keyframe interval 0…20 s.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct VideoToolboxSettings {
    pub codec: HardwareCodec,
    pub rate_control: VtRateControl,
    pub bitrate_kbps: u32,
    pub quality: u32,
    pub limit_bitrate: bool,
    pub max_bitrate_kbps: u32,
    pub max_bitrate_window_ms: u32,
    pub keyint_s: u32,
    pub profile: CodecProfile,
    pub bframes: bool,
    pub spatial_aq: SpatialAq,
}

impl Default for VideoToolboxSettings {
    fn default() -> Self {
        Self::for_codec(HardwareCodec::H264)
    }
}

impl VideoToolboxSettings {
    pub fn for_codec(codec: HardwareCodec) -> Self {
        Self {
            codec,
            rate_control: if constant_bit_rate_by_default() {
                VtRateControl::Cbr
            } else {
                VtRateControl::Abr
            },
            bitrate_kbps: DEFAULT_BITRATE_KBPS,
            quality: 60,
            limit_bitrate: false,
            max_bitrate_kbps: DEFAULT_BITRATE_KBPS,
            max_bitrate_window_ms: 1500,
            keyint_s: DEFAULT_KEYINT_S,
            profile: CodecProfile::for_codec(codec),
            bframes: true,
            spatial_aq: SpatialAq::Auto,
        }
    }
}

use serde::{Deserialize, Serialize};

use super::hardware_codec::HardwareCodec;
use super::hardware_settings::HardwareSettings;
use super::nvenc_settings::NvencSettings;
use super::preset_hardware_settings::PresetHardwareSettings;
use super::prores_settings::ProResSettings;
use super::video_encoder_settings::VideoEncoderSettings;
use super::videotoolbox_settings::VideoToolboxSettings;
use super::x264_settings::X264Settings;

/// One concrete video encoder the user can pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EncoderId {
    X264,
    VideoToolboxH264,
    VideoToolboxHevc,
    ProRes,
    NvencH264,
    NvencHevc,
    QsvH264,
    QsvHevc,
    AmfH264,
    AmfHevc,
    VaapiH264,
    VaapiHevc,
}

impl EncoderId {
    pub const ALL: [Self; 12] = [
        Self::X264,
        Self::VideoToolboxH264,
        Self::VideoToolboxHevc,
        Self::ProRes,
        Self::NvencH264,
        Self::NvencHevc,
        Self::QsvH264,
        Self::QsvHevc,
        Self::AmfH264,
        Self::AmfHevc,
        Self::VaapiH264,
        Self::VaapiHevc,
    ];

    pub const fn is_hardware(self) -> bool {
        !matches!(self, Self::X264)
    }

    /// Fresh settings for this encoder, with its own defaults.
    pub fn defaults(self) -> VideoEncoderSettings {
        use HardwareCodec::{H264, Hevc};
        match self {
            Self::X264 => VideoEncoderSettings::X264(X264Settings::default()),
            Self::VideoToolboxH264 => {
                VideoEncoderSettings::VideoToolbox(VideoToolboxSettings::for_codec(H264))
            }
            Self::VideoToolboxHevc => {
                VideoEncoderSettings::VideoToolbox(VideoToolboxSettings::for_codec(Hevc))
            }
            Self::ProRes => VideoEncoderSettings::ProRes(ProResSettings::default()),
            Self::NvencH264 => VideoEncoderSettings::Nvenc(NvencSettings::for_codec(H264)),
            Self::NvencHevc => VideoEncoderSettings::Nvenc(NvencSettings::for_codec(Hevc)),
            Self::QsvH264 => VideoEncoderSettings::Qsv(PresetHardwareSettings::for_codec(H264)),
            Self::QsvHevc => VideoEncoderSettings::Qsv(PresetHardwareSettings::for_codec(Hevc)),
            Self::AmfH264 => VideoEncoderSettings::Amf(PresetHardwareSettings::for_codec(H264)),
            Self::AmfHevc => VideoEncoderSettings::Amf(PresetHardwareSettings::for_codec(Hevc)),
            Self::VaapiH264 => VideoEncoderSettings::Vaapi(HardwareSettings::for_codec(H264)),
            Self::VaapiHevc => VideoEncoderSettings::Vaapi(HardwareSettings::for_codec(Hevc)),
        }
    }
}

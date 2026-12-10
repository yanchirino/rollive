use serde::{Deserialize, Serialize};

use super::encoder_id::EncoderId;
use super::hardware_codec::HardwareCodec;
use super::hardware_settings::HardwareSettings;
use super::nvenc_settings::NvencSettings;
use super::preset_hardware_settings::PresetHardwareSettings;
use super::prores_settings::ProResSettings;
use super::videotoolbox_settings::VideoToolboxSettings;
use super::x264_settings::X264Settings;

const X264_NO_BFRAMES: &str = "bframes=0";

/// The chosen video encoder with its own settings.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "family", rename_all = "camelCase")]
pub enum VideoEncoderSettings {
    X264(X264Settings),
    VideoToolbox(VideoToolboxSettings),
    ProRes(ProResSettings),
    Nvenc(NvencSettings),
    Qsv(PresetHardwareSettings),
    Amf(PresetHardwareSettings),
    Vaapi(HardwareSettings),
}

impl Default for VideoEncoderSettings {
    /// VideoToolbox on macOS, x264 elsewhere; a new setup swaps it for the probed hardware
    /// encoder.
    fn default() -> Self {
        if cfg!(target_os = "macos") {
            EncoderId::VideoToolboxH264.defaults()
        } else {
            EncoderId::X264.defaults()
        }
    }
}

impl VideoEncoderSettings {
    pub fn id(&self) -> EncoderId {
        let by_codec = |codec, h264, hevc| match codec {
            HardwareCodec::H264 => h264,
            HardwareCodec::Hevc => hevc,
        };
        match self {
            Self::X264(_) => EncoderId::X264,
            Self::VideoToolbox(s) => by_codec(
                s.codec,
                EncoderId::VideoToolboxH264,
                EncoderId::VideoToolboxHevc,
            ),
            Self::ProRes(_) => EncoderId::ProRes,
            Self::Nvenc(s) => by_codec(s.common.codec, EncoderId::NvencH264, EncoderId::NvencHevc),
            Self::Qsv(s) => by_codec(s.common.codec, EncoderId::QsvH264, EncoderId::QsvHevc),
            Self::Amf(s) => by_codec(s.common.codec, EncoderId::AmfH264, EncoderId::AmfHevc),
            Self::Vaapi(s) => by_codec(s.codec, EncoderId::VaapiH264, EncoderId::VaapiHevc),
        }
    }

    /// Target video bitrate, when the encoder works with one.
    pub fn bitrate_kbps(&self) -> Option<u32> {
        match self {
            Self::X264(s) => Some(s.bitrate_kbps),
            Self::VideoToolbox(s) => Some(s.bitrate_kbps),
            _ => self.hardware().map(|h| h.bitrate_kbps),
        }
    }

    /// Sets the target bitrate; encoders without one are left untouched.
    pub fn set_bitrate_kbps(&mut self, kbps: u32) {
        match self {
            Self::X264(s) => s.bitrate_kbps = kbps,
            Self::VideoToolbox(s) => s.bitrate_kbps = kbps,
            other => {
                if let Some(h) = other.hardware_mut() {
                    h.bitrate_kbps = kbps;
                }
            }
        }
    }

    fn hardware(&self) -> Option<&HardwareSettings> {
        match self {
            Self::Nvenc(NvencSettings { common, .. })
            | Self::Qsv(PresetHardwareSettings { common, .. })
            | Self::Amf(PresetHardwareSettings { common, .. })
            | Self::Vaapi(common) => Some(common),
            Self::X264(_) | Self::VideoToolbox(_) | Self::ProRes(_) => None,
        }
    }

    fn hardware_mut(&mut self) -> Option<&mut HardwareSettings> {
        match self {
            Self::Nvenc(NvencSettings { common, .. })
            | Self::Qsv(PresetHardwareSettings { common, .. })
            | Self::Amf(PresetHardwareSettings { common, .. })
            | Self::Vaapi(common) => Some(common),
            Self::X264(_) | Self::VideoToolbox(_) | Self::ProRes(_) => None,
        }
    }

    /// Fresh settings for `id` that keep this encoder's bitrate.
    #[must_use]
    pub fn switched_to(&self, id: EncoderId) -> Self {
        let mut settings = id.defaults();
        if let Some(kbps) = self.bitrate_kbps() {
            settings.set_bitrate_kbps(kbps);
        }
        settings
    }

    /// The default encoder of this platform at `kbps`.
    pub fn with_bitrate(kbps: u32) -> Self {
        let mut settings = Self::default();
        settings.set_bitrate_kbps(kbps);
        settings
    }

    /// The same encoder without frame reordering, for transports that cannot carry B-frames.
    #[must_use]
    pub fn without_bframes(&self) -> Self {
        let mut settings = self.clone();
        match &mut settings {
            Self::X264(s) => {
                s.options = format!("{} {X264_NO_BFRAMES}", s.options)
                    .trim()
                    .to_string();
            }
            Self::VideoToolbox(s) => s.bframes = false,
            other => {
                if let Some(h) = other.hardware_mut() {
                    h.bframes = 0;
                }
            }
        }
        settings
    }
}

use rollive_setup::{FrameRate, VideoEncoderSettings};

use super::{hardware_args, prores_args, videotoolbox_args, x264_args};

/// The libav encoder to open and the options that carry the user's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderArgs {
    pub codec: &'static str,
    pub options: Vec<(&'static str, String)>,
}

impl EncoderArgs {
    pub fn for_settings(
        settings: &VideoEncoderSettings,
        rate: FrameRate,
        low_latency: bool,
    ) -> Self {
        match settings {
            VideoEncoderSettings::X264(s) => x264_args::args(s, rate),
            VideoEncoderSettings::VideoToolbox(s) => videotoolbox_args::args(s, rate, low_latency),
            VideoEncoderSettings::ProRes(s) => prores_args::args(*s),
            VideoEncoderSettings::Nvenc(s) => hardware_args::nvenc(s, rate),
            VideoEncoderSettings::Qsv(s) => hardware_args::qsv(s, rate),
            VideoEncoderSettings::Amf(s) => hardware_args::amf(s, rate),
            VideoEncoderSettings::Vaapi(s) => hardware_args::vaapi(s, rate),
        }
    }

    /// The value set for `key`, if any.
    pub fn option(&self, key: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.as_str())
    }
}

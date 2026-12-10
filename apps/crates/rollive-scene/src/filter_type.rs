use serde::{Deserialize, Serialize};

/// What the "add filter" menu offers; each starts from neutral settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum FilterType {
    ColorCorrection,
    ChromaKey,
    Lut,
    CropPad,
    Scale,
    Sharpen,
    ColorKey,
    LumaKey,
    ImageMask,
    Scroll,
    RenderDelay,
    AsyncDelay,
    HdrTonemap,
    SdrOnHdr,
    BackgroundRemoval,
    Blur,
    BackgroundBlur,
    Gain,
    Polarity,
    NoiseSuppression,
    HighPass,
    NoiseGate,
    Compressor,
    Expander,
    UpwardCompressor,
    Limiter,
    Equalizer,
    Exciter,
    BassBoost,
    Monitor,
}

impl FilterType {
    pub const ALL: [Self; 30] = [
        Self::ColorCorrection,
        Self::ChromaKey,
        Self::Lut,
        Self::CropPad,
        Self::Scale,
        Self::Sharpen,
        Self::ColorKey,
        Self::LumaKey,
        Self::ImageMask,
        Self::Scroll,
        Self::RenderDelay,
        Self::AsyncDelay,
        Self::HdrTonemap,
        Self::SdrOnHdr,
        Self::BackgroundRemoval,
        Self::Blur,
        Self::BackgroundBlur,
        Self::Gain,
        Self::Polarity,
        Self::NoiseSuppression,
        Self::HighPass,
        Self::NoiseGate,
        Self::Compressor,
        Self::Expander,
        Self::UpwardCompressor,
        Self::Limiter,
        Self::Equalizer,
        Self::Exciter,
        Self::BassBoost,
        Self::Monitor,
    ];

    /// HDR filters need the 16-bit canvas; the 8-bit sRGB one has no range above SDR white.
    pub const fn available(self, wide_canvas: bool) -> bool {
        wide_canvas || !matches!(self, Self::HdrTonemap | Self::SdrOnHdr)
    }

    /// Runs on the NVIDIA Video Effects SDK, so it is offered only where the SDK is installed.
    pub const fn needs_nvidia_video(self) -> bool {
        matches!(
            self,
            Self::BackgroundRemoval | Self::Blur | Self::BackgroundBlur
        )
    }

    /// What the "add filter" menu lists, given whether the NVIDIA Video Effects SDK is there and
    /// whether the canvas is 16-bit.
    pub fn offered(nvidia_video: bool, wide_canvas: bool) -> Vec<Self> {
        Self::ALL
            .into_iter()
            .filter(|t| t.available(wide_canvas) && (nvidia_video || !t.needs_nvidia_video()))
            .collect()
    }
}

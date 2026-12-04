use rollive_setup::{ColorSettings, DownscaleFilter};

/// What the encoders receive: the output size, how the canvas is resampled to it and the colour
/// conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MixSettings {
    pub output: (u32, u32),
    pub filter: DownscaleFilter,
    pub color: ColorSettings,
}

use rollive_setup::{ColorSettings, FrameRate, OutputCanvas, VideoEncoderSettings};

use super::picture_key::PictureKey;

/// Everything that makes two video encoders interchangeable; outputs asking for equal settings
/// share one encoder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EncoderSettings {
    pub canvas: OutputCanvas,
    pub width: u32,
    pub height: u32,
    pub rate: FrameRate,
    pub color: ColorSettings,
    pub encoder: VideoEncoderSettings,
    /// Feeds a low-latency transport (WHIP, SRT), which gets no frame reordering.
    pub low_latency: bool,
    /// Follows live bitrate changes, so it is never shared with an output that expects the
    /// configured bitrate.
    pub dynamic: bool,
}

impl EncoderSettings {
    pub fn picture_key(&self) -> PictureKey {
        PictureKey {
            canvas: self.canvas,
            size: (self.width, self.height),
            color: self.color,
        }
    }
}

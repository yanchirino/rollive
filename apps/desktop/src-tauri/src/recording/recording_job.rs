use rollive_output::{OutputRequest, RecordingPlan};
use rollive_setup::{ColorSettings, FrameRate, VideoEncoderSettings};

use super::naming::Naming;

/// Everything a recording needs from its setup.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingJob {
    pub plan: RecordingPlan,
    pub request: OutputRequest,
    pub naming: Naming,
    pub iso: bool,
    pub rate: FrameRate,
    pub size: (u32, u32),
    pub color: ColorSettings,
    /// Encoder and audio bitrate of the per-source files.
    pub encoder: VideoEncoderSettings,
    pub audio_kbps: u32,
}

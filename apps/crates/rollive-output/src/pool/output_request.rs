use crate::encoding::{AudioEncoderSettings, EncoderSettings};

/// The encoders one output reads: an optional video encoder and one audio encoder per audio
/// track, in the order the output numbers its tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputRequest {
    pub video: Option<EncoderSettings>,
    pub audio: Vec<AudioEncoderSettings>,
}

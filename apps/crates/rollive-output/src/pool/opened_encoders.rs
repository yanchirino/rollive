use std::collections::HashMap;

use super::audio_worker::AudioWorker;
use super::output_request::OutputRequest;
use super::video_worker::VideoWorker;
use crate::encoding::{AudioEncoderSettings, EncoderSettings};

/// Encoders opened for one subscription before it joins the pool.
#[derive(Debug, Default)]
pub struct OpenedEncoders {
    pub video: Option<VideoWorker>,
    pub audio: Vec<(AudioEncoderSettings, AudioWorker)>,
}

impl OpenedEncoders {
    pub fn has_audio(&self, settings: AudioEncoderSettings) -> bool {
        self.audio.iter().any(|(s, _)| *s == settings)
    }

    /// Whether these and the pool's encoders hold every encoder `request` names; one of the
    /// pool's may have closed while these were opening.
    pub fn covers(
        &self,
        video: &HashMap<EncoderSettings, VideoWorker>,
        audio: &HashMap<AudioEncoderSettings, AudioWorker>,
        request: &OutputRequest,
    ) -> bool {
        let has_video = request
            .video
            .as_ref()
            .is_none_or(|s| self.video.is_some() || video.contains_key(s));
        let has_audio = request
            .audio
            .iter()
            .all(|s| self.has_audio(*s) || audio.contains_key(s));
        has_video && has_audio
    }
}

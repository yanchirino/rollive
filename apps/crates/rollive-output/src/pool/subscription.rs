use std::sync::Arc;

use super::bitrate_target::BitrateTarget;
use super::encoder_pool::EncoderPool;
use super::packet_sink::PacketSink;
use crate::encoding::{AudioEncoderSettings, EncoderSettings};
use crate::stream_spec::StreamSpec;

/// An output's hold on its encoders: the streams it receives, video first then audio, and
/// whether x264 replaced the chosen video encoder. Dropping it leaves the encoders.
pub struct Subscription {
    pool: EncoderPool,
    id: u64,
    sink: Arc<dyn PacketSink>,
    video: Option<EncoderSettings>,
    audio: Vec<AudioEncoderSettings>,
    specs: Vec<StreamSpec>,
    fallback: bool,
    bitrate: Option<BitrateTarget>,
}

impl Subscription {
    pub(super) fn new(pool: EncoderPool, id: u64, sink: Arc<dyn PacketSink>) -> Self {
        Self {
            pool,
            id,
            sink,
            video: None,
            audio: Vec::new(),
            specs: Vec::new(),
            fallback: false,
            bitrate: None,
        }
    }

    pub(super) fn add_video(
        &mut self,
        settings: EncoderSettings,
        spec: StreamSpec,
        fallback: bool,
        control: &BitrateTarget,
    ) {
        self.bitrate = settings.dynamic.then(|| control.clone());
        self.video = Some(settings);
        self.specs.push(spec);
        self.fallback = fallback;
    }

    pub(super) fn add_audio(&mut self, settings: AudioEncoderSettings, spec: StreamSpec) {
        self.audio.push(settings);
        self.specs.push(spec);
    }

    pub fn specs(&self) -> &[StreamSpec] {
        &self.specs
    }

    pub fn has_video(&self) -> bool {
        self.video.is_some()
    }

    pub fn fallback(&self) -> bool {
        self.fallback
    }

    /// The live bitrate of its video encoder, for a dynamic one only.
    pub fn bitrate(&self) -> Option<&BitrateTarget> {
        self.bitrate.as_ref()
    }
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription")
            .field("id", &self.id)
            .field("specs", &self.specs)
            .finish_non_exhaustive()
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.sink.release();
        self.pool
            .unsubscribe(self.id, self.video.as_ref(), &self.audio);
    }
}

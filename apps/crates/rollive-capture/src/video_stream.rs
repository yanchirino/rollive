use rollive_media::VideoFrame;

use crate::audio_buffer::AudioBuffer;
use crate::capture_failure::CaptureFailure;
use crate::frame_slot::FrameSlot;
use crate::session::Session;

/// A running capture; dropping it stops the capture.
#[derive(Debug)]
pub struct VideoStream {
    slot: FrameSlot,
    audio: Option<AudioBuffer>,
    _session: Session,
}

impl VideoStream {
    pub(crate) fn new(slot: FrameSlot, audio: Option<AudioBuffer>, session: Session) -> Self {
        Self {
            slot,
            audio,
            _session: session,
        }
    }

    /// The capture's own sound (screen, window and application captures), if it carries any.
    pub fn audio(&self) -> Option<&AudioBuffer> {
        self.audio.as_ref()
    }

    /// The newest frame since the last call, if any arrived.
    pub fn latest(&self) -> Option<VideoFrame> {
        self.slot.take()
    }

    pub fn failure(&self) -> Option<CaptureFailure> {
        self.slot.failure()
    }
}

use std::sync::{Mutex, PoisonError};

use rollive_media::AudioBlock;

use crate::audio_buffer::AudioBuffer;
use crate::handoff_reader::HandoffReader;

/// Where a capture's audio waits to be drained.
#[derive(Debug)]
pub(crate) enum AudioFeed {
    Buffer(AudioBuffer),
    Device(Mutex<HandoffReader>),
}

impl AudioFeed {
    pub(crate) fn drain(&self) -> AudioBlock {
        match self {
            Self::Buffer(buffer) => buffer.drain(),
            Self::Device(reader) => reader
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .drain(),
        }
    }
}

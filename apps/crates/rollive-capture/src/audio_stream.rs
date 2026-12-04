use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rollive_media::AudioBlock;

use crate::audio_buffer::AudioBuffer;
use crate::audio_feed::AudioFeed;
use crate::handoff_reader::HandoffReader;
use crate::session::Session;

/// What keeps a capture running: a device thread flag, or an OS capture session.
#[derive(Debug)]
#[allow(
    dead_code,
    reason = "the session is held only so its Drop stops the capture"
)]
pub(crate) enum Keep {
    Thread(Arc<AtomicBool>),
    Session(Session),
}

/// A running audio capture; dropping it stops the capture.
#[derive(Debug)]
pub struct AudioStream {
    feed: AudioFeed,
    keep: Keep,
}

impl AudioStream {
    pub(crate) fn new(buffer: AudioBuffer, keep: Keep) -> Self {
        Self {
            feed: AudioFeed::Buffer(buffer),
            keep,
        }
    }

    pub(crate) fn device(reader: HandoffReader, keep: Keep) -> Self {
        Self {
            feed: AudioFeed::Device(Mutex::new(reader)),
            keep,
        }
    }

    /// Samples captured since the last call.
    pub fn drain(&self) -> AudioBlock {
        self.feed.drain()
    }
}

impl Drop for AudioStream {
    fn drop(&mut self) {
        if let Keep::Thread(running) = &self.keep {
            running.store(false, Ordering::Relaxed);
        }
    }
}

use rtrb::Producer;

use crate::STEREO;

/// The writing end of an [`audio_ring`](crate::audio_ring); never locks nor allocates.
#[derive(Debug)]
pub struct AudioWriter {
    producer: Producer<f32>,
}

impl AudioWriter {
    pub(crate) fn new(producer: Producer<f32>) -> Self {
        Self { producer }
    }

    /// Queues interleaved stereo samples; what does not fit is dropped, since the oldest samples
    /// belong to the reader and cannot be reclaimed without a lock.
    pub fn push(&mut self, stereo: impl IntoIterator<Item = f32>) {
        let stereo_channels = usize::from(STEREO);
        let room = self.producer.slots() / stereo_channels * stereo_channels;
        if let Ok(chunk) = self.producer.write_chunk_uninit(room) {
            chunk.fill_from_iter(stereo);
        }
    }

    /// Stereo frames written and not yet read.
    pub fn queued(&self) -> usize {
        (self.producer.buffer().capacity() - self.producer.slots()) / usize::from(STEREO)
    }
}

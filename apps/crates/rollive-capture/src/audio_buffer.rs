use std::sync::{Arc, Mutex, PoisonError};

use rollive_media::AudioBlock;

/// Bounded hand-off from an audio callback; when the reader falls behind, the oldest samples go.
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    samples: Arc<Mutex<Vec<f32>>>,
    capacity: usize,
    channels: u16,
    sample_rate: u32,
}

impl AudioBuffer {
    pub fn new(channels: u16, sample_rate: u32, seconds: u32) -> Self {
        let capacity = sample_rate as usize * usize::from(channels) * seconds as usize;
        Self {
            samples: Arc::default(),
            capacity,
            channels,
            sample_rate,
        }
    }

    pub fn push(&self, samples: &[f32]) {
        let mut buffer = self.samples.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(samples);
        let overflow = buffer.len().saturating_sub(self.capacity);
        buffer.drain(..overflow);
    }

    pub fn drain(&self) -> AudioBlock {
        let samples =
            std::mem::take(&mut *self.samples.lock().unwrap_or_else(PoisonError::into_inner));
        AudioBlock {
            samples,
            channels: self.channels,
            sample_rate: self.sample_rate,
        }
    }
}

use rollive_media::AudioBlock;
use rtrb::Consumer;

use crate::STEREO;

/// The reading end of an [`audio_ring`](crate::audio_ring).
#[derive(Debug)]
pub struct AudioReader {
    consumer: Consumer<f32>,
    sample_rate: u32,
}

impl AudioReader {
    pub(crate) fn new(consumer: Consumer<f32>, sample_rate: u32) -> Self {
        Self {
            consumer,
            sample_rate,
        }
    }

    /// Plays queued stereo frames into `out` laid out with `channels`, then silence; never locks
    /// nor allocates, so an output callback can call it.
    pub fn fill(&mut self, out: &mut [f32], channels: u16) {
        let channels = usize::from(channels.max(1));
        let stereo_channels = usize::from(STEREO);
        let frames = (out.len() / channels).min(self.consumer.slots() / stereo_channels);
        out.fill(0.0);
        let Ok(chunk) = self.consumer.read_chunk(frames * stereo_channels) else {
            return;
        };
        let (first, second) = chunk.as_slices();
        let pairs = first
            .chunks_exact(stereo_channels)
            .chain(second.chunks_exact(stereo_channels));
        for (frame, pair) in out.chunks_mut(channels).zip(pairs) {
            if channels == 1 {
                frame[0] = f32::midpoint(pair[0], pair[1]);
            } else {
                frame[..stereo_channels].copy_from_slice(pair);
            }
        }
        chunk.commit_all();
    }

    /// Every sample queued since the last call.
    pub fn drain(&mut self) -> AudioBlock {
        let queued = self.consumer.slots();
        let samples = self
            .consumer
            .read_chunk(queued)
            .map_or_default(|chunk| chunk.into_iter().collect());
        AudioBlock {
            samples,
            channels: STEREO,
            sample_rate: self.sample_rate,
        }
    }
}

use std::collections::VecDeque;

use rollive_media::units::STEREO;

use crate::buffering::TICK_FRAMES;

/// A source's pending stereo audio and the engine-clock frame its first sample plays at.
#[derive(Debug, Default)]
pub struct SourceBuffer {
    start: i64,
    samples: VecDeque<f32>,
}

impl SourceBuffer {
    pub fn end(&self) -> i64 {
        self.start + frames(self.samples.len())
    }

    /// Appends audio ending at `end`; within `smoothing` frames of the buffered end it is taken as
    /// contiguous so arrival jitter does not open gaps. Returns the frame the audio starts at.
    pub fn push(&mut self, end: i64, stereo: &[f32], smoothing: i64) -> i64 {
        let start = end - frames(stereo.len());
        if self.samples.is_empty() || (start - self.end()).abs() > smoothing {
            self.samples.clear();
            self.start = start;
        }
        let first = self.end();
        self.samples.extend(stereo);
        first
    }

    /// One tick of audio from frame `from`: what is older is discarded, what is missing is silence.
    pub fn take(&mut self, from: i64) -> Vec<f32> {
        let late = usize::try_from(from - self.start).unwrap_or(0);
        let dropped = late.min(self.samples.len() / STEREO);
        self.samples.drain(..dropped * STEREO);
        self.start = if self.samples.is_empty() {
            from
        } else {
            self.start + frames(dropped * STEREO)
        };
        let mut out = vec![0.0; TICK_FRAMES * STEREO];
        let Ok(offset) = usize::try_from(self.start - from) else {
            return out;
        };
        if offset >= TICK_FRAMES {
            return out;
        }
        let count = (TICK_FRAMES - offset).min(self.samples.len() / STEREO);
        for (slot, sample) in out[offset * STEREO..]
            .iter_mut()
            .zip(self.samples.drain(..count * STEREO))
        {
            *slot = sample;
        }
        self.start += frames(count * STEREO);
        out
    }
}

fn frames(samples: usize) -> i64 {
    i64::try_from(samples / STEREO).unwrap_or(i64::MAX)
}

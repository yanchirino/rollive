use std::collections::VecDeque;

use rollive_media::units::STEREO;

/// Feeds stereo blocks of any length to a per-channel processor that works on fixed frames.
/// Output runs one frame behind, starting with silence, so every block keeps its length.
#[derive(Debug, Clone)]
pub struct FrameBlocker {
    frame: usize,
    pending: [Vec<f32>; STEREO],
    ready: [VecDeque<f32>; STEREO],
}

impl FrameBlocker {
    pub fn new(frame: usize) -> Self {
        let primed = || VecDeque::from(vec![0.0; frame]);
        Self {
            frame,
            pending: [Vec::new(), Vec::new()],
            ready: [primed(), primed()],
        }
    }

    /// `run(channel, input, output)` processes one whole frame of one channel in place of
    /// `output`.
    pub fn process(&mut self, stereo: &mut [f32], mut run: impl FnMut(usize, &[f32], &mut [f32])) {
        let mut output = vec![0.0; self.frame];
        for channel in 0..STEREO {
            let pending = &mut self.pending[channel];
            pending.extend(stereo.iter().skip(channel).step_by(STEREO));
            let whole = pending.len() / self.frame * self.frame;
            for frame in pending[..whole].chunks_exact(self.frame) {
                run(channel, frame, &mut output);
                self.ready[channel].extend(&output);
            }
            pending.drain(..whole);
        }
        for frame in stereo.as_chunks_mut::<STEREO>().0 {
            for (channel, sample) in frame.iter_mut().enumerate() {
                *sample = self.ready[channel].pop_front().unwrap_or(0.0);
            }
        }
    }
}

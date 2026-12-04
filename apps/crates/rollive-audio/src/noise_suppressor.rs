use nnnoiseless::{DenoiseState, FRAME_SIZE};

use crate::frame_blocker::FrameBlocker;
use crate::pcm_scale::PCM_SCALE;

/// `RNNoise` per stereo channel on its fixed 10 ms frames.
#[derive(Clone)]
pub struct NoiseSuppressor {
    states: [Box<DenoiseState<'static>>; 2],
    blocker: FrameBlocker,
}

impl std::fmt::Debug for NoiseSuppressor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NoiseSuppressor").finish_non_exhaustive()
    }
}

impl Default for NoiseSuppressor {
    fn default() -> Self {
        Self {
            states: [DenoiseState::new(), DenoiseState::new()],
            blocker: FrameBlocker::new(FRAME_SIZE),
        }
    }
}

impl NoiseSuppressor {
    /// Expects 48 kHz interleaved stereo, the engine rate `RNNoise` was trained on.
    pub fn process(&mut self, stereo: &mut [f32]) {
        let mut scaled = [0.0; FRAME_SIZE];
        let states = &mut self.states;
        self.blocker.process(stereo, |channel, input, output| {
            for (to, from) in scaled.iter_mut().zip(input) {
                *to = from * PCM_SCALE;
            }
            states[channel].process_frame(output, &scaled);
            for sample in output.iter_mut() {
                *sample /= PCM_SCALE;
            }
        });
    }
}

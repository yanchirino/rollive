#![allow(unsafe_code, reason = "FFI to the vendored speexdsp preprocessor")]

use std::ffi::{c_int, c_void};
use std::ptr::NonNull;

use rollive_media::units::MS_PER_SECOND;

use crate::frame_blocker::FrameBlocker;
use crate::pcm_scale::PCM_SCALE;

/// 10 ms frames, the size the preprocessor is tuned for.
const FRAME_MS: u64 = 10;
const SET_DENOISE: c_int = 0;
const SET_NOISE_SUPPRESS: c_int = 18;

#[repr(C)]
struct State {
    _opaque: [u8; 0],
}

unsafe extern "C" {
    fn speex_preprocess_state_init(frame_size: c_int, sampling_rate: c_int) -> *mut State;
    fn speex_preprocess_state_destroy(st: *mut State);
    fn speex_preprocess_ctl(st: *mut State, request: c_int, ptr: *mut c_void) -> c_int;
    fn speex_preprocess_run(st: *mut State, x: *mut i16) -> c_int;
}

struct Preprocessor(NonNull<State>);

// SAFETY: the state is only touched through `&mut self`, never shared between threads.
unsafe impl Send for Preprocessor {}

impl Drop for Preprocessor {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `speex_preprocess_state_init` and is dropped once.
        unsafe { speex_preprocess_state_destroy(self.0.as_ptr()) };
    }
}

/// Speex noise suppression per stereo channel, on 10 ms frames.
pub struct SpeexSuppressor {
    states: Vec<Preprocessor>,
    blocker: FrameBlocker,
}

impl std::fmt::Debug for SpeexSuppressor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpeexSuppressor").finish_non_exhaustive()
    }
}

impl SpeexSuppressor {
    /// `level_db` is the most noise is attenuated, −60…0.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "frame sizes and rates fit in i32"
    )]
    pub fn new(level_db: f32, rate: u32) -> Self {
        let frame = (u64::from(rate) * FRAME_MS / MS_PER_SECOND) as usize;
        let mut level = level_db.clamp(-60.0, 0.0) as c_int;
        let states = (0..2)
            .filter_map(|_| {
                // SAFETY: plain constructor; a null result is filtered out.
                let state = unsafe { speex_preprocess_state_init(frame as c_int, rate as c_int) };
                let state = NonNull::new(state)?;
                let mut on: c_int = 1;
                // SAFETY: valid state; both requests take an `int*`.
                unsafe {
                    speex_preprocess_ctl(state.as_ptr(), SET_DENOISE, (&raw mut on).cast());
                    speex_preprocess_ctl(
                        state.as_ptr(),
                        SET_NOISE_SUPPRESS,
                        (&raw mut level).cast(),
                    );
                }
                Some(Preprocessor(state))
            })
            .collect();
        Self {
            states,
            blocker: FrameBlocker::new(frame),
        }
    }

    #[allow(
        clippy::cast_possible_truncation,
        reason = "samples are clamped to the 16-bit range first"
    )]
    pub fn process(&mut self, stereo: &mut [f32]) {
        let states = &self.states;
        let mut pcm = Vec::new();
        self.blocker.process(stereo, |channel, input, output| {
            let Some(state) = states.get(channel) else {
                output.fill(0.0);
                return;
            };
            pcm.clear();
            pcm.extend(
                input
                    .iter()
                    .map(|s| (s * PCM_SCALE).clamp(-PCM_SCALE, PCM_SCALE - 1.0) as i16),
            );
            // SAFETY: `pcm` holds exactly the frame size the state was created with.
            unsafe { speex_preprocess_run(state.0.as_ptr(), pcm.as_mut_ptr()) };
            for (out, sample) in output.iter_mut().zip(&pcm) {
                *out = f32::from(*sample) / PCM_SCALE;
            }
        });
    }
}

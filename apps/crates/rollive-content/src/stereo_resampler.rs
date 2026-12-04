#![allow(
    unsafe_code,
    reason = "swr_set_compensation has no safe binding in this libav wrapper"
)]

use ffmpeg_next::ffi;
use ffmpeg_next::format::{Sample, sample};
use ffmpeg_next::software::resampling;
use ffmpeg_next::{ChannelLayout, frame};
use rollive_media::units::STEREO;

const OUTPUT: Sample = Sample::F32(sample::Type::Packed);
const BYTES_PER_SAMPLE: usize = size_of::<f32>();
const SLACK: usize = 256;

type Shape = (Sample, ChannelLayout, u32, u32);

/// Converts audio frames to interleaved stereo f32. The filter state carries over between frames,
/// so consecutive frames resample as one continuous signal; the libav context is rebuilt only
/// when the input format, layout or rate, or the output rate, changes.
#[allow(missing_debug_implementations, reason = "libav resampler is not Debug")]
#[derive(Default)]
pub struct StereoResampler {
    context: Option<(Shape, resampling::Context)>,
}

impl StereoResampler {
    /// `input` is read at its declared rate; one without a declared layout gets the default
    /// layout for its channel count.
    pub fn convert(&mut self, input: &mut frame::Audio, rate: u32) -> Vec<f32> {
        self.resample(input, rate, None)
    }

    /// Same, with `delta` output frames added (dropped when negative) spread over this frame,
    /// to keep up with a device whose clock drifts from the input's.
    pub fn stretch(&mut self, input: &mut frame::Audio, rate: u32, delta: i32) -> Vec<f32> {
        self.resample(input, rate, Some(delta))
    }

    fn resample(&mut self, input: &mut frame::Audio, rate: u32, delta: Option<i32>) -> Vec<f32> {
        if input.channel_layout().is_empty() {
            input.set_channel_layout(ChannelLayout::default(i32::from(input.channels())));
        }
        let shape = (
            input.format(),
            input.channel_layout(),
            input.rate().max(1),
            rate,
        );
        let stale = self.context.as_ref().is_none_or(|(s, _)| *s != shape);
        if stale {
            self.context = resampling::Context::get(
                shape.0,
                shape.1,
                shape.2,
                OUTPUT,
                ChannelLayout::STEREO,
                rate,
            )
            .ok()
            .map(|context| (shape, context));
        }
        let Some((_, context)) = self.context.as_mut() else {
            return Vec::new();
        };
        let expected = input.samples() * rate as usize / shape.2 as usize;
        // Arming compensation reinitializes a context that was not resampling, so a stretching
        // context is armed before its first frame instead of mid-stream.
        if let Some(delta) = delta
            && (stale || delta != 0)
        {
            compensate(context, delta, expected);
        }
        let delta = delta.unwrap_or(0);
        // Sized for the rate change, the stretch and resampler latency; libav sets the real count.
        let capacity = expected + delta.unsigned_abs() as usize + SLACK;
        let mut out = frame::Audio::new(OUTPUT, capacity, ChannelLayout::STEREO);
        out.set_rate(rate);
        if context.run(input, &mut out).is_err() {
            return Vec::new();
        }
        // `plane()` sizes packed audio by samples per channel; read every interleaved value.
        let bytes = out.samples() * STEREO * BYTES_PER_SAMPLE;
        let data = out.data(0);
        data[..bytes.min(data.len())]
            .as_chunks::<BYTES_PER_SAMPLE>()
            .0
            .iter()
            .map(|b| f32::from_ne_bytes(*b))
            .collect()
    }
}

/// Spreads `delta` over the `frames` this call produces; libav caps each call's output at the
/// compensation distance, so it must count the stretched length.
fn compensate(context: &mut resampling::Context, delta: i32, frames: usize) {
    let distance = i32::try_from(frames)
        .unwrap_or(i32::MAX)
        .saturating_add(delta)
        .max(1);
    // SAFETY: the context is a live SwrContext owned by `context`; libav switches it to
    // resampling mode itself when the rates match.
    unsafe {
        ffi::swr_set_compensation(context.as_mut_ptr(), delta, distance);
    }
}

use ffmpeg_next::frame;
use rollive_media::units::AUDIO_RATE;
use rollive_scene::NORMAL_SPEED_PERCENT;

use crate::stereo_resampler::StereoResampler;

/// Converts decoded audio to interleaved stereo f32 at [`AUDIO_RATE`]. At another speed the input
/// is read as if recorded at a rate scaled the same way, so the pitch follows the speed.
#[allow(missing_debug_implementations, reason = "libav resampler is not Debug")]
pub struct AudioResampler {
    speed_percent: u32,
    stereo: StereoResampler,
}

impl AudioResampler {
    pub fn new(speed_percent: u32) -> Self {
        Self {
            speed_percent,
            stereo: StereoResampler::default(),
        }
    }

    pub fn convert(&mut self, decoded: &frame::Audio) -> Vec<f32> {
        let rate = u32::try_from(
            u64::from(decoded.rate()) * u64::from(self.speed_percent)
                / u64::from(NORMAL_SPEED_PERCENT),
        )
        .unwrap_or(u32::MAX)
        .max(1);
        let mut input = decoded.clone();
        input.set_rate(rate);
        self.stereo.convert(&mut input, AUDIO_RATE)
    }
}

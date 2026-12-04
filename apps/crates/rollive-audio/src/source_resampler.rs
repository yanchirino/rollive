use ffmpeg_next::format::{Sample, sample};
use ffmpeg_next::{ChannelLayout, frame};
use rollive_content::StereoResampler;
use rollive_media::AudioBlock;
use rollive_media::units::STEREO;

const FORMAT: Sample = Sample::F32(sample::Type::Packed);

/// One source's conversion to interleaved stereo at the engine rate; consecutive blocks resample
/// as one continuous signal.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
#[derive(Default)]
pub struct SourceResampler {
    stereo: StereoResampler,
}

impl SourceResampler {
    pub fn process(&mut self, block: &AudioBlock, rate: u32) -> Vec<f32> {
        let channels = block.channels.max(1);
        if block.sample_rate == rate && usize::from(channels) == STEREO {
            self.stereo = StereoResampler::default();
            return block.samples.clone();
        }
        self.through_libav(block, rate, None)
    }

    /// Like [`Self::process`] but stretched by `delta` frames over the block (shrunk when
    /// negative), always through libav so the stretch stays continuous across blocks.
    pub fn process_stretched(&mut self, block: &AudioBlock, rate: u32, delta: i32) -> Vec<f32> {
        self.through_libav(block, rate, Some(delta))
    }

    fn through_libav(&mut self, block: &AudioBlock, rate: u32, delta: Option<i32>) -> Vec<f32> {
        if block.samples.is_empty() {
            return Vec::new();
        }
        let channels = block.channels.max(1);
        let frames = block.samples.len() / usize::from(channels);
        let layout = ChannelLayout::default(i32::from(channels));
        let mut input = frame::Audio::new(FORMAT, frames, layout);
        input.set_rate(block.sample_rate);
        let bytes: Vec<u8> = block.samples[..frames * usize::from(channels)]
            .iter()
            .flat_map(|s| s.to_ne_bytes())
            .collect();
        input.data_mut(0)[..bytes.len()].copy_from_slice(&bytes);
        match delta {
            Some(delta) => self.stereo.stretch(&mut input, rate, delta),
            None => self.stereo.convert(&mut input, rate),
        }
    }
}

use std::time::Instant;

use rollive_audio::{DriftCompensator, SourceResampler};
use rollive_capture::{AudioOutput, start_audio_output};
use rollive_media::AudioBlock;
use rollive_media::units::STEREO;

use super::open_retry::OpenRetry;
use crate::encoding::CHANNELS;

/// One monitoring device, open only while something is sent to it, stretched to the device's own
/// clock so its latency holds.
#[derive(Default)]
#[allow(missing_debug_implementations, reason = "holds a libav resampler")]
pub struct Monitor {
    output: Option<(String, AudioOutput)>,
    retrying: String,
    retry: OpenRetry,
    resampler: SourceResampler,
    drift: DriftCompensator,
}

impl Monitor {
    pub fn sync(&mut self, device: &str, wanted: bool) {
        self.sync_at(device, wanted, Instant::now());
    }

    /// Closes the device when unwanted, changed or failed; opens it when wanted, retrying a device
    /// that would not open only once its wait is over.
    pub fn sync_at(&mut self, device: &str, wanted: bool, now: Instant) {
        let stale = self
            .output
            .as_ref()
            .is_some_and(|(open, output)| open != device || output.failed());
        if !wanted || stale {
            self.output = None;
        }
        if !wanted || self.retrying != device {
            device.clone_into(&mut self.retrying);
            self.retry = OpenRetry::default();
        }
        if wanted && self.output.is_none() && self.retry.due(now) {
            match start_audio_output(device) {
                Ok(output) => {
                    self.output = Some((device.to_string(), output));
                    self.retry = OpenRetry::default();
                    self.drift = DriftCompensator::default();
                }
                Err(_) => self.retry.failed(now),
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.output.is_some()
    }

    pub fn retry(&self) -> OpenRetry {
        self.retry
    }

    pub fn play(&mut self, stereo: &[f32], rate: u32) {
        if let Some((_, output)) = &mut self.output {
            let block = AudioBlock {
                samples: stereo.to_vec(),
                channels: CHANNELS,
                sample_rate: rate,
            };
            let device_rate = output.sample_rate();
            let frames = stereo.len() / STEREO * device_rate as usize / rate.max(1) as usize;
            let delta = self.drift.delta(output.queued(), frames, device_rate);
            output.push(&self.resampler.process_stretched(&block, device_rate, delta));
        }
    }
}

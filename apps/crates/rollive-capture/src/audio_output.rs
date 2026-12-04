use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cpal::traits::{DeviceTrait, StreamTrait};

use crate::audio_devices::{device_config, find_device};
use crate::audio_direction::AudioDirection;
use crate::audio_ring::audio_ring;
use crate::audio_writer::AudioWriter;
use crate::error::CaptureError;
use crate::stream_thread::spawn;

/// Short on purpose: monitoring that lags behind the room is worse than a dropout.
const BUFFER_SECONDS: u32 = 1;

/// A running playback device fed with stereo samples; dropping it stops playback.
#[derive(Debug)]
pub struct AudioOutput {
    writer: AudioWriter,
    sample_rate: u32,
    running: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
}

impl AudioOutput {
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Queues interleaved stereo samples at [`Self::sample_rate`].
    pub fn push(&mut self, stereo: &[f32]) {
        self.writer.push(stereo.iter().copied());
    }

    /// Stereo frames queued and not yet played.
    pub fn queued(&self) -> usize {
        self.writer.queued()
    }

    /// Whether the device reported an error, such as being unplugged, and stopped playing.
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

/// Opens an output device (empty or `"default"` = system default).
pub fn start_audio_output(id: &str) -> Result<AudioOutput, CaptureError> {
    let id = id.to_string();
    let failed = Arc::new(AtomicBool::new(false));
    let broken = Arc::clone(&failed);
    let ((writer, sample_rate), running) = spawn(move || {
        let device = find_device(&cpal::default_host(), AudioDirection::Output, &id)?;
        let config = device_config(&device, AudioDirection::Output)?;
        let channels = config.channels();
        let sample_rate = config.sample_rate();
        let (writer, mut reader) = audio_ring(sample_rate, BUFFER_SECONDS);
        let stream = device
            .build_output_stream(
                config.into(),
                move |out: &mut [f32], _| reader.fill(out, channels),
                move |_| broken.store(true, Ordering::Relaxed),
                None,
            )
            .map_err(CaptureError::backend)?;
        stream.play().map_err(CaptureError::backend)?;
        Ok((stream, (writer, sample_rate)))
    })?;
    Ok(AudioOutput {
        writer,
        sample_rate,
        running,
        failed,
    })
}

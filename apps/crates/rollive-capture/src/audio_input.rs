use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, StreamTrait};

use crate::audio_devices::{
    default_device, device_config, device_id, find_device, follows_default,
};
use crate::audio_direction::AudioDirection;
use crate::audio_reader::AudioReader;
use crate::audio_ring::audio_ring;
use crate::audio_stream::{AudioStream, Keep};
use crate::channel_map::to_stereo;
use crate::device_watch::{Watch, watch};
use crate::error::CaptureError;
use crate::handoff_reader::HandoffReader;

const BUFFER_SECONDS: u32 = 1;
const POLL: Duration = Duration::from_millis(100);

/// How a device's channels become Rollive's stereo mix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSetup {
    pub downmix: bool,
    pub map: Vec<i32>,
}

impl Default for ChannelSetup {
    fn default() -> Self {
        Self {
            downmix: true,
            map: Vec::new(),
        }
    }
}

/// Opens an input device (empty or `"default"` follows the system default) and keeps it open:
/// it is reopened when the default changes or the device fails, as long as the stream lives.
pub fn start_audio_input(id: &str) -> Result<AudioStream, CaptureError> {
    start_audio_device(AudioDirection::Input, id, ChannelSetup::default())
}

/// Same for any device, recording what it records or what it plays.
pub fn start_audio_device(
    direction: AudioDirection,
    id: &str,
    channels: ChannelSetup,
) -> Result<AudioStream, CaptureError> {
    let running = Arc::new(AtomicBool::new(true));
    let (ready, started) = mpsc::channel();
    let (handoff, rings) = mpsc::channel();
    let (alive, id) = (Arc::clone(&running), id.to_string());
    thread::spawn(move || supervise(direction, &id, &channels, &handoff, &alive, &ready));
    started.recv().map_err(CaptureError::backend)??;
    Ok(AudioStream::device(
        HandoffReader::new(rings),
        Keep::Thread(running),
    ))
}

/// How many channels the device records (or plays), for building its channel map.
pub fn device_channels(direction: AudioDirection, id: &str) -> Result<u16, CaptureError> {
    let device = find_device(&cpal::default_host(), direction, id)?;
    Ok(device_config(&device, direction)?.channels())
}

fn open(
    direction: AudioDirection,
    id: &str,
    channels: &ChannelSetup,
    handoff: &mpsc::Sender<AudioReader>,
    failed: &Arc<AtomicBool>,
) -> Result<(cpal::Stream, String), CaptureError> {
    let host = cpal::default_host();
    let device = find_device(&host, direction, id)?;
    let config = device_config(&device, direction)?;
    let device_channels = config.channels();
    let (mut writer, reader) = audio_ring(config.sample_rate(), BUFFER_SECONDS);
    let (setup, broken) = (channels.clone(), Arc::clone(failed));
    failed.store(false, Ordering::Relaxed);
    let stream = device
        .build_input_stream(
            config.into(),
            move |data: &[f32], _| {
                writer.push(to_stereo(data, device_channels, setup.downmix, &setup.map));
            },
            move |_| broken.store(true, Ordering::Relaxed),
            None,
        )
        .map_err(CaptureError::backend)?;
    stream.play().map_err(CaptureError::backend)?;
    handoff.send(reader).map_err(CaptureError::backend)?;
    Ok((stream, device_id(&device)))
}

/// cpal streams are not `Send`, so the device lives on this thread, which reopens it as needed.
fn supervise(
    direction: AudioDirection,
    id: &str,
    channels: &ChannelSetup,
    handoff: &mpsc::Sender<AudioReader>,
    running: &AtomicBool,
    ready: &mpsc::Sender<Result<(), CaptureError>>,
) {
    let failed = Arc::new(AtomicBool::new(false));
    let mut current = match open(direction, id, channels, handoff, &failed) {
        Ok(opened) => {
            let _ = ready.send(Ok(()));
            Some(opened)
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    while running.load(Ordering::Relaxed) {
        thread::sleep(POLL);
        let host = cpal::default_host();
        let default = default_device(&host, direction).map(|d| device_id(&d));
        let opened = current.as_ref().map_or("", |(_, opened)| opened.as_str());
        let lost = current.is_none() || failed.load(Ordering::Relaxed);
        if let Watch::ReopenAfter(delay) =
            watch(follows_default(id), opened, default.as_deref(), lost)
        {
            thread::sleep(delay);
            drop(current.take());
            current = open(direction, id, channels, handoff, &failed).ok();
        }
    }
}

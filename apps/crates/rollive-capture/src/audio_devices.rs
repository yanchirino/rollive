use cpal::traits::{DeviceTrait, HostTrait};

use crate::audio_device_info::AudioDeviceInfo;
use crate::audio_direction::AudioDirection;
use crate::error::CaptureError;

/// The id that follows whatever the system default device is.
pub const DEFAULT_DEVICE: &str = "default";

pub fn audio_inputs() -> Result<Vec<AudioDeviceInfo>, CaptureError> {
    infos(AudioDirection::Input)
}

pub fn audio_outputs() -> Result<Vec<AudioDeviceInfo>, CaptureError> {
    infos(AudioDirection::Output)
}

fn infos(direction: AudioDirection) -> Result<Vec<AudioDeviceInfo>, CaptureError> {
    Ok(devices(&cpal::default_host(), direction)?
        .into_iter()
        .filter_map(|device| {
            let id = device.id().ok()?.to_string();
            let name = device.description().ok()?.name().to_string();
            Some(AudioDeviceInfo { id, name })
        })
        .collect())
}

/// The device with `id`, or the system default when `id` is empty or [`DEFAULT_DEVICE`].
pub fn find_device(
    host: &cpal::Host,
    direction: AudioDirection,
    id: &str,
) -> Result<cpal::Device, CaptureError> {
    if follows_default(id) {
        default_device(host, direction)
    } else {
        devices(host, direction)
            .unwrap_or_default()
            .into_iter()
            .find(|d| device_id(d) == id)
    }
    .ok_or_else(|| CaptureError::NotFound(id.into()))
}

pub fn device_config(
    device: &cpal::Device,
    direction: AudioDirection,
) -> Result<cpal::SupportedStreamConfig, CaptureError> {
    match direction {
        AudioDirection::Input => device.default_input_config(),
        AudioDirection::Output => device.default_output_config(),
    }
    .map_err(CaptureError::backend)
}

pub fn follows_default(id: &str) -> bool {
    id.is_empty() || id == DEFAULT_DEVICE
}

fn devices(
    host: &cpal::Host,
    direction: AudioDirection,
) -> Result<Vec<cpal::Device>, CaptureError> {
    match direction {
        AudioDirection::Input => host.input_devices().map(Iterator::collect),
        AudioDirection::Output => host.output_devices().map(Iterator::collect),
    }
    .map_err(CaptureError::backend)
}

pub fn default_device(host: &cpal::Host, direction: AudioDirection) -> Option<cpal::Device> {
    match direction {
        AudioDirection::Input => host.default_input_device(),
        AudioDirection::Output => host.default_output_device(),
    }
}

pub fn device_id(device: &cpal::Device) -> String {
    device
        .id()
        .map_or_else(|_| String::new(), |id| id.to_string())
}

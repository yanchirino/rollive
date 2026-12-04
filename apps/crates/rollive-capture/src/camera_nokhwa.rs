use nokhwa::pixel_format::RgbAFormat;
use nokhwa::utils::{ApiBackend, CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::{CallbackCamera, nokhwa_initialize, query};
use rollive_media::Frame;
use rollive_scene::CameraFormat;

use crate::camera_formats::CameraFormats;
use crate::camera_info::CameraInfo;
use crate::error::CaptureError;
use crate::frame_slot::FrameSlot;

/// Stops the camera stream on drop.
pub struct CameraSession(CallbackCamera);

impl std::fmt::Debug for CameraSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CameraSession")
    }
}

impl CameraSession {
    #[allow(
        clippy::unused_self,
        reason = "same signature as the macOS session, which has audio"
    )]
    pub fn audio(&self) -> Option<crate::audio_buffer::AudioBuffer> {
        None
    }
}

impl Drop for CameraSession {
    fn drop(&mut self) {
        let _ = self.0.stop_stream();
    }
}

/// Cameras by name: system indices change when devices come and go, names do not.
pub fn cameras() -> Result<Vec<CameraInfo>, CaptureError> {
    nokhwa_initialize(|_| {});
    Ok(query(ApiBackend::Auto)
        .map_err(CaptureError::backend)?
        .iter()
        .map(|c| CameraInfo {
            id: c.human_name(),
            name: c.human_name(),
        })
        .collect())
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "same signature as the macOS backend, which can fail"
)]
pub fn formats(_camera: &CameraInfo) -> Result<CameraFormats, CaptureError> {
    Ok(CameraFormats::default())
}

pub fn start(
    camera: &CameraInfo,
    _format: CameraFormat,
    _buffering: bool,
    slot: FrameSlot,
) -> Result<CameraSession, CaptureError> {
    let index = cameras()?
        .iter()
        .position(|c| c.id == camera.id)
        .and_then(|i| u32::try_from(i).ok())
        .ok_or_else(|| CaptureError::NotFound(camera.id.clone()))?;
    let format = RequestedFormat::new::<RgbAFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
    let mut camera = CallbackCamera::new(CameraIndex::Index(index), format, move |buffer| {
        if let Ok(image) = buffer.decode_image::<RgbAFormat>() {
            slot.put(
                Frame {
                    width: image.width(),
                    height: image.height(),
                    rgba: image.into_raw(),
                }
                .into(),
            );
        }
    })
    .map_err(CaptureError::backend)?;
    camera.open_stream().map_err(CaptureError::backend)?;
    Ok(CameraSession(camera))
}

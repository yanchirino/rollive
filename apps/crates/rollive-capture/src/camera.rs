use rollive_scene::CameraFormat;

#[cfg(target_os = "macos")]
use crate::camera_avf as backend;
#[cfg(not(target_os = "macos"))]
use crate::camera_nokhwa as backend;

pub use backend::CameraSession;

use crate::camera_formats::CameraFormats;
use crate::camera_info::CameraInfo;
use crate::camera_resolve::resolve;
use crate::error::CaptureError;
use crate::frame_slot::FrameSlot;

pub fn cameras() -> Result<Vec<CameraInfo>, CaptureError> {
    backend::cameras()
}

fn find(id: &str) -> Result<CameraInfo, CaptureError> {
    let mut all = cameras()?;
    let index = resolve(id, &all).ok_or_else(|| CaptureError::NotFound(id.into()))?;
    Ok(all.swap_remove(index))
}

pub fn formats(id: &str) -> Result<CameraFormats, CaptureError> {
    backend::formats(&find(id)?)
}

pub fn start(
    id: &str,
    format: CameraFormat,
    buffering: bool,
    slot: FrameSlot,
) -> Result<CameraSession, CaptureError> {
    backend::start(&find(id)?, format, buffering, slot)
}

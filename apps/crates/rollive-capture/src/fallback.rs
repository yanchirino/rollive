use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use rollive_media::{Frame, VideoFrame};

use crate::application_info::ApplicationInfo;
use crate::audio_buffer::AudioBuffer;
use crate::display_info::DisplayInfo;
use crate::error::CaptureError;
use crate::frame_slot::FrameSlot;
use crate::video_target::VideoTarget;
use crate::window_info::WindowInfo;

const POLL: Duration = Duration::from_millis(33);

/// Stops the polling thread on drop.
#[derive(Debug)]
pub struct Session(Arc<AtomicBool>);

impl Drop for Session {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

pub fn displays() -> Result<Vec<DisplayInfo>, CaptureError> {
    xcap::Monitor::all()
        .map_err(CaptureError::backend)?
        .iter()
        .map(|m| {
            Ok(DisplayInfo {
                id: m.id().map_err(CaptureError::backend)?.to_string(),
                name: m.name().map_err(CaptureError::backend)?,
                width: m.width().map_err(CaptureError::backend)?,
                height: m.height().map_err(CaptureError::backend)?,
                x: m.x().map_err(CaptureError::backend)?,
                y: m.y().map_err(CaptureError::backend)?,
            })
        })
        .collect()
}

pub fn windows(
    _show_hidden: bool,
    show_empty_names: bool,
) -> Result<Vec<WindowInfo>, CaptureError> {
    let entries = xcap::Window::all()
        .map_err(CaptureError::backend)?
        .iter()
        .filter_map(|w| {
            Some(WindowInfo {
                id: w.id().ok()?.to_string(),
                title: w.title().unwrap_or_default(),
                app: w.app_name().unwrap_or_default(),
            })
        })
        .collect();
    Ok(crate::window_list::window_list(entries, show_empty_names))
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "same signature as the macOS backend, which can fail"
)]
pub fn applications() -> Result<Vec<ApplicationInfo>, CaptureError> {
    Ok(Vec::new())
}

#[allow(
    clippy::unnecessary_wraps,
    reason = "same signature as the macOS backend, which can fail"
)]
pub fn start(
    target: &VideoTarget,
    slot: FrameSlot,
    _audio: AudioBuffer,
) -> Result<Session, CaptureError> {
    let running = Arc::new(AtomicBool::new(true));
    let alive = running.clone();
    let target = target.clone();
    thread::spawn(move || {
        while alive.load(Ordering::Relaxed) {
            if let Some(frame) = grab(&target) {
                slot.put(frame);
            }
            thread::sleep(POLL);
        }
    });
    Ok(Session(running))
}

fn grab(target: &VideoTarget) -> Option<VideoFrame> {
    let image = match target {
        VideoTarget::Display { id, .. } => xcap::Monitor::all()
            .ok()?
            .into_iter()
            .find(|m| id.is_empty() || m.id().ok().map(|v| v.to_string()) == Some(id.clone()))?
            .capture_image()
            .ok()?,
        VideoTarget::Camera { .. } | VideoTarget::Application { .. } => return None,
        VideoTarget::Window { id, .. } => xcap::Window::all()
            .ok()?
            .into_iter()
            .find(|w| w.id().ok().map(|v| v.to_string()) == Some(id.clone()))?
            .capture_image()
            .ok()?,
    };
    Some(
        Frame {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        }
        .into(),
    )
}

pub fn start_system_audio(
    _app: Option<&str>,
    _buffer: crate::audio_buffer::AudioBuffer,
) -> Result<Session, CaptureError> {
    Err(CaptureError::backend(
        "system audio capture is not available on this platform yet",
    ))
}

mod application_info;
mod audio_buffer;
mod audio_device_info;
mod audio_devices;
mod audio_direction;
mod audio_feed;
mod audio_input;
mod audio_output;
mod audio_reader;
mod audio_ring;
mod audio_stream;
mod audio_writer;
mod camera;
#[cfg(target_os = "macos")]
mod camera_avf;
mod camera_formats;
mod camera_info;
mod camera_mode;
#[cfg(not(target_os = "macos"))]
mod camera_nokhwa;
mod camera_resolve;
mod capture_failure;
mod capture_size;
mod channel_map;
mod device_watch;
mod display_info;
mod error;
mod frame_slot;
mod handoff_reader;
mod screen_access;
mod screen_options;
mod session;
mod stream_thread;
mod system_audio;
mod video_stream;
mod video_target;
mod window_info;
mod window_list;

#[cfg(not(target_os = "macos"))]
#[path = "fallback.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;

pub use application_info::ApplicationInfo;
pub use audio_buffer::AudioBuffer;
pub use audio_device_info::AudioDeviceInfo;
pub use audio_devices::{DEFAULT_DEVICE, audio_inputs, audio_outputs};
pub use audio_direction::AudioDirection;
pub use audio_input::{ChannelSetup, device_channels, start_audio_device, start_audio_input};
pub use audio_output::{AudioOutput, start_audio_output};
pub use audio_reader::AudioReader;
pub use audio_ring::audio_ring;
pub use audio_stream::AudioStream;
pub use audio_writer::AudioWriter;
pub use camera_formats::CameraFormats;
pub use camera_info::CameraInfo;
pub use camera_mode::{CameraMode, best_first};
pub use camera_resolve::resolve as resolve_camera;
pub use capture_failure::CaptureFailure;
pub use capture_size::{ResizeTracker, minimum_frame_interval, window_pixels};
pub use channel_map::to_stereo;
pub use device_watch::{Watch, watch};
pub use display_info::DisplayInfo;
pub use error::CaptureError;
pub use frame_slot::FrameSlot;
pub use screen_access::ScreenAccess;
pub use screen_options::ScreenOptions;
pub use system_audio::start_system_audio;
pub use video_stream::VideoStream;
pub use video_target::VideoTarget;
pub use window_info::WindowInfo;
pub use window_list::window_list;

use rollive_media::units::AUDIO_RATE;
use session::Session;

#[allow(
    clippy::cast_possible_truncation,
    reason = "two channels fit any width"
)]
const STEREO: u16 = rollive_media::units::STEREO as u16;
const CAPTURE_AUDIO_SECONDS: u32 = 2;

static SCREEN_ACCESS: ScreenAccess = ScreenAccess::new();

/// Whether the system refused the last screen, window, application or system sound capture.
pub fn screen_denied() -> bool {
    SCREEN_ACCESS.denied()
}

pub fn displays() -> Result<Vec<DisplayInfo>, CaptureError> {
    platform::displays()
}

/// Capturable windows; `show_hidden` adds windows off screen, `show_empty_names` untitled ones.
pub fn windows(show_hidden: bool, show_empty_names: bool) -> Result<Vec<WindowInfo>, CaptureError> {
    platform::windows(show_hidden, show_empty_names)
}

pub fn applications() -> Result<Vec<ApplicationInfo>, CaptureError> {
    platform::applications()
}

pub fn cameras() -> Result<Vec<CameraInfo>, CaptureError> {
    camera::cameras()
}

pub fn camera_formats(id: &str) -> Result<CameraFormats, CaptureError> {
    camera::formats(id)
}

/// Starts capturing `target`; frames arrive in [`VideoStream::latest`].
pub fn start(target: &VideoTarget) -> Result<VideoStream, CaptureError> {
    let slot = FrameSlot::default();
    let (session, audio) = if let VideoTarget::Camera {
        id,
        format,
        buffering,
    } = target
    {
        let camera = camera::start(id, *format, *buffering, slot.clone())?;
        let audio = camera.audio();
        (Session::Camera(camera), audio)
    } else {
        let audio = AudioBuffer::new(STEREO, AUDIO_RATE, CAPTURE_AUDIO_SECONDS);
        let session = Session::Screen(platform::start(target, slot.clone(), audio.clone())?);
        (session, Some(audio))
    };
    Ok(VideoStream::new(slot, audio, session))
}

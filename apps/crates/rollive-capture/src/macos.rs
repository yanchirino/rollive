use screencapturekit::prelude::*;
use screencapturekit::shareable_content::SCShareableContentInfo;
use screencapturekit::stream::ErrorHandler;

use std::sync::{Arc, Mutex, PoisonError};

use rollive_media::units::AUDIO_RATE;
use rollive_media::{VideoFrame, pixel_buffer_frame};

use crate::STEREO;
use crate::application_info::ApplicationInfo;
use crate::audio_buffer::AudioBuffer;
use crate::capture_failure::CaptureFailure;
use crate::capture_size::{ResizeTracker, minimum_frame_interval, window_pixels};
use crate::display_info::DisplayInfo;
use crate::error::CaptureError;
use crate::frame_slot::FrameSlot;
use crate::screen_options::ScreenOptions;
use crate::video_target::VideoTarget;
use crate::window_info::WindowInfo;
use crate::window_list::window_list;

/// Keeps the `ScreenCaptureKit` stream alive; stopping happens on drop.
pub struct Session(SCStream);

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.0.stop_capture();
    }
}

const QUEUE_DEPTH: u32 = 8;
/// Half floats in linear light with SDR white at 1.0, the convention of the wide canvas.
const EXTENDED_LINEAR_SRGB: &str = "kCGColorSpaceExtendedLinearSRGB";
const SCREEN_NUMBER: &str = "NSScreenNumber";

#[allow(unsafe_code)]
fn display_uuid(display_id: u32) -> String {
    // SAFETY: ColorSync returns a retained UUID for any display id; it is only read here.
    let uuid = unsafe { objc2_color_sync::CGDisplayCreateUUIDFromDisplayID(display_id) };
    objc2_core_foundation::CFUUID::new_string(None, Some(&uuid))
        .map_or_else(String::new, |s| s.to_string())
}

fn pixel_size(display_id: u32, fallback: (u32, u32)) -> (u32, u32) {
    let Some(mode) = objc2_core_graphics::CGDisplayCopyDisplayMode(display_id) else {
        return fallback;
    };
    let width = objc2_core_graphics::CGDisplayMode::pixel_width(Some(&mode));
    let height = objc2_core_graphics::CGDisplayMode::pixel_height(Some(&mode));
    (
        u32::try_from(width).unwrap_or(fallback.0),
        u32::try_from(height).unwrap_or(fallback.1),
    )
}

/// The display a stored id names: its UUID, a numeric id saved earlier, or the main display.
fn find_display<'a>(displays: &'a [SCDisplay], id: &str) -> Option<&'a SCDisplay> {
    if id.is_empty() {
        return displays.first();
    }
    displays
        .iter()
        .find(|d| display_uuid(d.display_id()) == id || d.display_id().to_string() == id)
}

/// Localized display names by display id. `AppKit` only answers on the main thread, where Tauri
/// runs synchronous commands; elsewhere the names stay empty and the UI numbers the displays.
#[allow(unsafe_code)]
fn screen_names() -> std::collections::HashMap<u32, String> {
    let Some(main) = objc2::MainThreadMarker::new() else {
        return std::collections::HashMap::new();
    };
    let key = objc2_foundation::NSString::from_str(SCREEN_NUMBER);
    objc2_app_kit::NSScreen::screens(main)
        .iter()
        .filter_map(|screen| {
            let description = screen.deviceDescription();
            let number = description.objectForKey(&key)?;
            let number = number.downcast::<objc2_foundation::NSNumber>().ok()?;
            Some((
                number.unsignedIntValue(),
                screen.localizedName().to_string(),
            ))
        })
        .collect()
}

fn require_screen_access() -> Result<(), CaptureError> {
    crate::SCREEN_ACCESS.check(
        objc2_core_graphics::CGPreflightScreenCaptureAccess,
        objc2_core_graphics::CGRequestScreenCaptureAccess,
    )
}

fn shareable_content() -> Result<SCShareableContent, CaptureError> {
    require_screen_access()?;
    SCShareableContent::get().map_err(CaptureError::backend)
}

pub fn displays() -> Result<Vec<DisplayInfo>, CaptureError> {
    let content = shareable_content()?;
    let names = screen_names();
    Ok(content
        .displays()
        .iter()
        .map(|d| {
            let frame = d.frame();
            let (width, height) = pixel_size(d.display_id(), (d.width(), d.height()));
            #[allow(
                clippy::cast_possible_truncation,
                reason = "desktop origins fit in i32"
            )]
            let (x, y) = (frame.origin.x as i32, frame.origin.y as i32);
            DisplayInfo {
                id: display_uuid(d.display_id()),
                name: names.get(&d.display_id()).cloned().unwrap_or_default(),
                width,
                height,
                x,
                y,
            }
        })
        .collect())
}

pub fn windows(show_hidden: bool, show_empty_names: bool) -> Result<Vec<WindowInfo>, CaptureError> {
    require_screen_access()?;
    let content = SCShareableContent::create()
        .with_on_screen_windows_only(!show_hidden)
        .get()
        .map_err(CaptureError::backend)?;
    let entries = content
        .windows()
        .iter()
        .map(|w| WindowInfo {
            id: w.window_id().to_string(),
            title: w.title().unwrap_or_default(),
            app: w
                .owning_application()
                .map_or_else(String::new, |a| a.application_name()),
        })
        .collect();
    Ok(window_list(entries, show_empty_names))
}

pub fn applications() -> Result<Vec<ApplicationInfo>, CaptureError> {
    let content = shareable_content()?;
    let mut apps: Vec<ApplicationInfo> = content
        .applications()
        .iter()
        .map(|a| ApplicationInfo {
            name: a.application_name(),
            bundle_id: a.bundle_identifier(),
        })
        .filter(|a| !a.bundle_id.is_empty() && !a.name.is_empty())
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps.dedup_by(|a, b| a.bundle_id == b.bundle_id);
    Ok(apps)
}

fn own_application(content: &SCShareableContent) -> Vec<SCRunningApplication> {
    let pid = i32::try_from(std::process::id()).unwrap_or_default();
    content
        .applications()
        .into_iter()
        .filter(|a| a.process_id() == pid)
        .collect()
}

/// The content filter and starting pixel size for a screen, window or application target.
fn content_for(
    content: &SCShareableContent,
    target: &VideoTarget,
) -> Result<(SCContentFilter, (u32, u32), ScreenOptions, bool), CaptureError> {
    let displays = content.displays();
    match target {
        VideoTarget::Display { id, options } => {
            let display =
                find_display(&displays, id).ok_or_else(|| CaptureError::NotFound(id.clone()))?;
            let own = if options.hide_rollive {
                own_application(content)
            } else {
                Vec::new()
            };
            let own: Vec<&SCRunningApplication> = own.iter().collect();
            let filter = SCContentFilter::create()
                .with_display(display)
                .with_excluding_applications(&own, &[])
                .build()
                .map_err(CaptureError::backend)?;
            let size = pixel_size(display.display_id(), (display.width(), display.height()));
            Ok((filter, size, *options, false))
        }
        VideoTarget::Window { id, options } => {
            let windows = content.windows();
            let window = windows
                .iter()
                .find(|w| w.window_id().to_string() == *id)
                .ok_or_else(|| CaptureError::NotFound(id.clone()))?;
            let filter = SCContentFilter::create()
                .with_window(window)
                .build()
                .map_err(CaptureError::backend)?;
            let frame = window.frame();
            let scale = SCShareableContentInfo::for_filter(&filter)
                .map_or(1.0, |info| f64::from(info.point_pixel_scale()));
            let size = window_pixels((frame.size.width, frame.size.height), 1.0, scale);
            Ok((filter, size, *options, true))
        }
        VideoTarget::Application {
            display,
            bundle_id,
            options,
        } => {
            let screen = find_display(&displays, display)
                .ok_or_else(|| CaptureError::NotFound(display.clone()))?;
            let apps = content.applications();
            let app = apps
                .iter()
                .find(|a| a.bundle_identifier() == *bundle_id)
                .ok_or_else(|| CaptureError::NotFound(bundle_id.clone()))?;
            let filter = SCContentFilter::create()
                .with_display(screen)
                .with_including_applications(&[app], &[])
                .with_include_menu_bar(true)
                .build()
                .map_err(CaptureError::backend)?;
            let size = pixel_size(screen.display_id(), (screen.width(), screen.height()));
            Ok((filter, size, *options, false))
        }
        VideoTarget::Camera { id, .. } => Err(CaptureError::NotFound(id.clone())),
    }
}

fn configuration(size: (u32, u32), options: ScreenOptions, window: bool) -> SCStreamConfiguration {
    let (value, timescale) = minimum_frame_interval(options.frame_rate);
    let format = if options.hdr {
        PixelFormat::RGhA
    } else {
        PixelFormat::BGRA
    };
    let config = SCStreamConfiguration::new()
        .with_width(size.0.max(1))
        .with_height(size.1.max(1))
        .with_pixel_format(format)
        .with_shows_cursor(options.show_cursor)
        .with_queue_depth(QUEUE_DEPTH)
        .with_minimum_frame_interval(&CMTime::new(value, timescale))
        .with_background_color_rgba(0.0, 0.0, 0.0, 0.0)
        .with_captures_audio(true)
        .with_sample_rate(AUDIO_RATE.cast_signed())
        .with_channel_count(i32::from(STEREO))
        .with_excludes_current_process_audio(true);
    let config = if options.hdr {
        config
            .with_color_space_name(EXTENDED_LINEAR_SRGB)
            .unwrap_or_else(|_| config_fallback(size))
    } else {
        config
    };
    if window {
        config
            .clone()
            .with_includes_child_windows(true)
            .unwrap_or(config)
    } else {
        config
    }
}

fn config_fallback(size: (u32, u32)) -> SCStreamConfiguration {
    SCStreamConfiguration::new()
        .with_width(size.0.max(1))
        .with_height(size.1.max(1))
}

/// Follows the size the frames report and reconfigures the stream when it changes, so a resized
/// window or a display mode change keeps its native pixel size.
fn follow_size(
    stream: &Arc<Mutex<Option<SCStream>>>,
    tracker: &Mutex<ResizeTracker>,
    base: &SCStreamConfiguration,
    size: (u32, u32),
) {
    let Some(changed) = tracker
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .observe(size)
    else {
        return;
    };
    let Some(stream) = stream
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    else {
        return;
    };
    let config = base.clone().with_width(changed.0).with_height(changed.1);
    std::thread::spawn(move || {
        let _ = stream.update_configuration(&config);
    });
}

fn frame_size(sample: &CMSampleBuffer, window: bool) -> Option<(u32, u32)> {
    if window {
        let info = sample.frame_info()?;
        let rect = info.content_rect?;
        Some(window_pixels(
            (rect.size.width, rect.size.height),
            info.content_scale.unwrap_or(1.0),
            info.scale_factor.unwrap_or(1.0),
        ))
    } else {
        let buffer = sample.pixel_buffer()?;
        Some((
            u32::try_from(buffer.width()).ok()?,
            u32::try_from(buffer.height()).ok()?,
        ))
    }
}

pub fn start(
    target: &VideoTarget,
    slot: FrameSlot,
    audio: AudioBuffer,
) -> Result<Session, CaptureError> {
    let content = shareable_content()?;
    let (filter, size, options, window) = content_for(&content, target)?;
    let config = configuration(size, options, window);
    let stopped = slot.clone();
    let delegate = ErrorHandler::new(move |error| {
        stopped.fail(CaptureFailure::Stopped(error.to_string()));
    });
    let mut stream =
        SCStream::new_with_delegate(&filter, &config, delegate).map_err(CaptureError::backend)?;
    let shared: Arc<Mutex<Option<SCStream>>> = Arc::new(Mutex::new(None));
    let tracker = Mutex::new(ResizeTracker::new(size));
    let handle = Arc::clone(&shared);
    stream
        .add_output_handler(
            move |sample: CMSampleBuffer, kind: SCStreamOutputType| {
                if kind != SCStreamOutputType::Screen {
                    return;
                }
                if let Some(size) = frame_size(&sample, window) {
                    follow_size(&handle, &tracker, &config, size);
                }
                if let Some(frame) = read_frame(&sample) {
                    slot.put(frame);
                }
            },
            SCStreamOutputType::Screen,
        )
        .map_err(CaptureError::backend)?;
    add_audio_handler(&mut stream, audio)?;
    stream.start_capture().map_err(CaptureError::backend)?;
    *shared.lock().unwrap_or_else(PoisonError::into_inner) = Some(stream.clone());
    Ok(Session(stream))
}

#[allow(unsafe_code)]
fn read_frame(sample: &CMSampleBuffer) -> Option<VideoFrame> {
    let buffer = sample.pixel_buffer()?;
    let raw = std::ptr::NonNull::new(buffer.as_ptr().cast::<objc2_core_video::CVPixelBuffer>())?;
    // SAFETY: `buffer` keeps the pixel buffer alive for the call, which retains what it keeps.
    pixel_buffer_frame(unsafe { raw.as_ref() })
}

/// The stream must carry video too; a tiny frame keeps that cost negligible.
const AUDIO_ONLY_SIZE: u32 = 2;

/// System audio (or one application's audio, by bundle id or the name saved earlier) as
/// interleaved stereo at 48 kHz, without
/// Rollive's own sound so monitoring does not feed back.
pub fn start_system_audio(app: Option<&str>, buffer: AudioBuffer) -> Result<Session, CaptureError> {
    let content = shareable_content()?;
    let displays = content.displays();
    let display = displays
        .first()
        .ok_or_else(|| CaptureError::NotFound(String::new()))?;
    let builder = SCContentFilter::create().with_display(display);
    let filter = match app {
        None => builder.with_excluding_windows(&[]).build(),
        Some(name) => {
            let apps = content.applications();
            let target = apps
                .iter()
                .find(|a| a.bundle_identifier() == name)
                .or_else(|| apps.iter().find(|a| a.application_name() == name))
                .ok_or_else(|| CaptureError::NotFound(name.to_string()))?;
            builder
                .with_excluding_windows(&[])
                .with_including_applications(&[target], &[])
                .build()
        }
    }
    .map_err(CaptureError::backend)?;
    let config = SCStreamConfiguration::new()
        .with_width(AUDIO_ONLY_SIZE)
        .with_height(AUDIO_ONLY_SIZE)
        .with_captures_audio(true)
        .with_sample_rate(AUDIO_RATE.cast_signed())
        .with_channel_count(i32::from(STEREO))
        .with_excludes_current_process_audio(true);
    let mut stream = SCStream::new(&filter, &config).map_err(CaptureError::backend)?;
    add_audio_handler(&mut stream, buffer)?;
    stream.start_capture().map_err(CaptureError::backend)?;
    Ok(Session(stream))
}

fn add_audio_handler(stream: &mut SCStream, buffer: AudioBuffer) -> Result<(), CaptureError> {
    stream
        .add_output_handler(
            move |sample: CMSampleBuffer, kind: SCStreamOutputType| {
                if kind == SCStreamOutputType::Audio
                    && let Some(stereo) = read_audio(&sample)
                {
                    buffer.push(&stereo);
                }
            },
            SCStreamOutputType::Audio,
        )
        .map_err(CaptureError::backend)?;
    Ok(())
}

/// `ScreenCaptureKit` delivers one float buffer per channel; the mixer wants them interleaved.
fn read_audio(sample: &CMSampleBuffer) -> Option<Vec<f32>> {
    let list = sample.audio_buffer_list().ok()?;
    let planes: Vec<Vec<f32>> = (&list)
        .into_iter()
        .map(|buffer| {
            buffer
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|bytes| f32::from_le_bytes(*bytes))
                .collect()
        })
        .collect();
    let left = planes.first()?;
    let right = planes.get(1).unwrap_or(left);
    Some(left.iter().zip(right).flat_map(|(l, r)| [*l, *r]).collect())
}

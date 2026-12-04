//! Needs a real display, a camera and the Screen Recording permission: `cargo test -- --ignored`.

use std::time::{Duration, Instant};

use rollive_capture::{ScreenOptions, VideoTarget, displays, start, windows};
use rollive_media::{PixelFormat, VideoFrame};
use rollive_scene::{CameraFormat, SessionPreset};

fn first_screen_frame(target: &VideoTarget) -> (VideoFrame, rollive_capture::VideoStream) {
    let stream = start(target).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let frame = loop {
        if let Some(frame) = stream.latest() {
            break frame;
        }
        assert!(Instant::now() < deadline, "no frame within 5 s");
        std::thread::sleep(Duration::from_millis(50));
    };
    (frame, stream)
}

#[test]
#[ignore = "requires a display and screen recording permission"]
fn captures_the_main_display_at_its_native_pixel_size() {
    let displays = displays().unwrap();
    let main = &displays[0];
    let target = VideoTarget::Display {
        id: main.id.clone(),
        options: ScreenOptions::default(),
    };
    let (frame, stream) = first_screen_frame(&target);
    println!(
        "{} {}x{} -> {}x{}",
        main.name, main.width, main.height, frame.width, frame.height
    );
    assert_eq!((frame.width, frame.height), (main.width, main.height));
    assert_eq!(frame.format, PixelFormat::Bgra8);
    assert_eq!(
        frame.bytes().unwrap().len(),
        frame.format.byte_len(frame.width, frame.height)
    );
    std::thread::sleep(Duration::from_millis(500));
    assert!(stream.audio().is_some());
}

#[test]
#[ignore = "requires screen recording permission and an open window"]
fn captures_a_window_and_an_application() {
    let windows = windows(false, false).unwrap();
    let window = windows.first().expect("an open window");
    let (frame, _stream) = first_screen_frame(&VideoTarget::Window {
        id: window.id.clone(),
        options: ScreenOptions::default(),
    });
    println!("window {} {}x{}", window.title, frame.width, frame.height);
    assert!(frame.width > 1 && frame.height > 1);
    let apps = rollive_capture::applications().unwrap();
    let finder = apps
        .iter()
        .find(|a| a.bundle_id == "com.apple.finder")
        .expect("Finder runs");
    let (frame, _stream) = first_screen_frame(&VideoTarget::Application {
        display: String::new(),
        bundle_id: finder.bundle_id.clone(),
        options: ScreenOptions::default(),
    });
    assert!(frame.width > 1);
}

fn frame_of(format: CameraFormat, id: &str, size: Option<(u32, u32)>) -> VideoFrame {
    let stream = start(&VideoTarget::Camera {
        id: id.into(),
        format,
        buffering: true,
    })
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(frame) = stream.latest()
            && size.is_none_or(|s| s == (frame.width, frame.height))
        {
            return frame;
        }
        assert!(
            Instant::now() < deadline,
            "no camera frame of {size:?} within 5 s"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "requires cameras and camera permission"]
fn every_camera_opens_with_the_high_preset_and_its_best_mode() {
    for camera in rollive_capture::cameras().unwrap() {
        let formats = rollive_capture::camera_formats(&camera.id).unwrap();
        let frame = frame_of(CameraFormat::default(), &camera.id, None);
        println!(
            "{} High: {}x{} {formats:?}",
            camera.name, frame.width, frame.height
        );
        assert!(formats.presets.contains(&SessionPreset::High));
        assert_eq!(frame.format, PixelFormat::Nv12);
        let best = formats.modes[0];
        let mode = CameraFormat::Mode {
            width: best.width,
            height: best.height,
            fps: best.fps,
        };
        frame_of(mode, &camera.id, Some((best.width, best.height)));
    }
}

#[test]
#[ignore = "requires a microphone"]
fn default_devices_report_their_channels() {
    use rollive_capture::{AudioDirection, DEFAULT_DEVICE, device_channels};

    assert!(device_channels(AudioDirection::Input, DEFAULT_DEVICE).unwrap() >= 1);
    assert!(device_channels(AudioDirection::Output, "").unwrap() >= 1);
}

#[test]
#[ignore = "requires a microphone and microphone permission"]
fn captures_default_microphone() {
    let _ = rollive_capture::audio_inputs().unwrap();
    let stream = rollive_capture::start_audio_input("").unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_ne!(stream.drain().samples.len(), 0);
}

#[test]
#[ignore = "requires an audio output device"]
fn plays_on_default_output() {
    let _ = rollive_capture::audio_outputs().unwrap();
    let mut output = rollive_capture::start_audio_output("").unwrap();
    output.push(&vec![0.0; output.sample_rate() as usize]);
    assert_ne!(output.sample_rate(), 0);
}

#[test]
#[ignore = "requires screen recording permission"]
fn captures_system_audio() {
    let stream = rollive_capture::start_system_audio(None).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let block = stream.drain();
    assert_eq!((block.channels, block.sample_rate), (2, 48_000));
}

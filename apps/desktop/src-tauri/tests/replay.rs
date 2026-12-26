use std::thread;
use std::time::Duration;

use rollive_desktop::encoding::recording_request;
use rollive_desktop::replay::{ReplayHandle, ReplayJob, replay_name, replay_target};
use rollive_media::VideoPlanes;
use rollive_output::{EncoderPool, KeyedPicture, PictureKey};
use rollive_setup::{
    ColorFormat, RecordingContainer, Setup, SetupKind, VideoEncoderSettings, X264Preset,
    X264Settings,
};

const SIZE: (u32, u32) = (64, 36);

fn small_setup() -> Setup {
    let mut setup = Setup::new("A", SetupKind::Record, "Escena");
    setup.video.base_width = SIZE.0;
    setup.video.base_height = SIZE.1;
    setup.video.output_width = SIZE.0;
    setup.video.output_height = SIZE.1;
    setup.stream.encoder = VideoEncoderSettings::X264(X264Settings {
        preset: X264Preset::Ultrafast,
        keyint_s: 1,
        ..X264Settings::default()
    });
    setup
}

#[test]
fn target_follows_the_recording_settings() {
    let mut setup = small_setup();
    assert_eq!(replay_target(&setup), None);
    setup.recording.replay.enabled = true;
    assert_eq!(
        replay_target(&setup),
        Some(ReplayJob {
            request: recording_request(&setup),
            seconds: 20,
            megabytes: 512,
        })
    );
    setup.recording.replay.seconds = 0;
    assert_eq!(replay_target(&setup), None);
}

#[test]
fn names_join_prefix_format_and_suffix() {
    assert_eq!(
        replay_name("Repetición", "2026", "", true),
        "Repetición 2026"
    );
    assert_eq!(replay_name("Clip", "a b", "fin", false), "Clip_a_b_fin");
    assert_eq!(replay_name("", "x", "", true), "x");
}

#[test]
fn handle_buffers_saves_and_stops() {
    let dir = tempfile::tempdir().unwrap();
    let pool = EncoderPool::default();
    let mut setup = small_setup();
    setup.recording.replay.enabled = true;
    let handle = ReplayHandle::default();
    let container = RecordingContainer::HybridMp4;
    assert!(handle.save(dir.path(), "x", container, true).is_err());
    handle.sync(&pool, replay_target(&setup));
    handle.sync(&pool, replay_target(&setup));
    assert!(handle.is_active());
    let shapes = ColorFormat::Nv12.planes(SIZE.0, SIZE.1);
    let key = PictureKey {
        canvas: rollive_setup::OutputCanvas::Main,
        size: SIZE,
        color: setup.video.color,
    };
    for i in 0..60_u8 {
        let picture = VideoPlanes {
            width: SIZE.0,
            height: SIZE.1,
            planes: shapes.iter().map(|s| vec![i * 3; s.len()]).collect(),
        };
        pool.push_video(KeyedPicture::new(key, picture));
        pool.push_audio(&[vec![0.0; 3200]]);
        thread::sleep(Duration::from_millis(3));
    }
    thread::sleep(Duration::from_millis(100));
    let saving = {
        let (handle, dir) = (handle.clone(), dir.path().to_path_buf());
        thread::spawn(move || handle.save(&dir, "Clip 1", container, true))
    };
    while !saving.is_finished() {
        handle.sync(&pool, replay_target(&setup));
        assert!(handle.is_active());
    }
    let saved = saving.join().unwrap().unwrap();
    assert!(saved.to_string_lossy().ends_with("Clip 1.mp4"));
    handle.sync(&pool, None);
    assert!(!handle.is_active());
    assert!(!pool.is_active());
}

#[test]
fn a_buffer_stopped_by_hand_stays_off_until_started() {
    let pool = EncoderPool::default();
    let mut setup = small_setup();
    setup.recording.replay.enabled = true;
    let handle = ReplayHandle::default();
    handle.sync(&pool, replay_target(&setup));
    assert!(handle.is_active());
    handle.stop();
    assert!(!handle.is_active());
    handle.sync(&pool, replay_target(&setup));
    assert!(!handle.is_active(), "the setup does not restart it");
    handle.start();
    handle.sync(&pool, replay_target(&setup));
    assert!(handle.is_active());
    handle.sync(&pool, None);
    assert!(!pool.is_active());
}

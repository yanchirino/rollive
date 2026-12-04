use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use rollive_desktop::media::{MediaHub, PlaybackClock, StatusThrottle};
use rollive_render::{Canvas, Compositor, Gpu, ItemFades, compose};
use rollive_scene::{
    MediaCommand, MediaSettings, MediaState, MediaStatus, SceneId, SourceId, SourceKind,
};
use rollive_setup::{Setup, SetupKind, SourceHotkey};

#[path = "support/media_files.rs"]
mod media_files;
use async_delay::async_delay;
use heard::heard;

#[path = "support/async_delay.rs"]
mod async_delay;
#[path = "support/heard.rs"]
mod heard;

const SETTLE: Duration = Duration::from_millis(15);
const SETTLE_ROUNDS: usize = 20;

fn setup_with(settings: MediaSettings) -> (Setup, SourceId) {
    let mut setup = Setup::new("A", SetupKind::Record, "Escena");
    let id = setup
        .scenes
        .add_source(setup.scenes.program, "Vídeo", SourceKind::Media(settings))
        .unwrap();
    (setup, id)
}

fn local(path: &Path) -> MediaSettings {
    MediaSettings::local(&path.to_string_lossy())
}

struct Stage {
    compositor: Compositor,
    hub: MediaHub,
    start: Instant,
}

impl Stage {
    fn new() -> Self {
        Self {
            compositor: Compositor::new(Gpu::headless().expect("gpu available"), (16, 16)),
            hub: MediaHub::default(),
            start: Instant::now(),
        }
    }

    fn upload(&mut self, setup: &Setup, now: Instant) {
        self.hub.sync(&setup.scenes, now);
        for (id, change) in self.hub.frames(&setup.scenes, now) {
            change.apply(&mut self.compositor, id);
        }
    }

    fn at(&self, ms: u64) -> Instant {
        self.start + Duration::from_millis(ms)
    }

    /// The program's top-left luma at `ms`, once decoding has caught up with it.
    fn luma(&mut self, setup: &Setup, ms: u64) -> u8 {
        let now = self.at(ms);
        for _ in 0..SETTLE_ROUNDS {
            self.upload(setup, now);
            thread::sleep(SETTLE);
        }
        self.upload(setup, now);
        let draws = compose(
            &setup.scenes,
            setup.scenes.program,
            (16, 16),
            &ItemFades::default(),
        )
        .draws;
        self.compositor.render(Canvas::Program, &draws);
        self.compositor.read_canvas(Canvas::Program).unwrap().rgba[0]
    }

    fn status(&self, source: SourceId, ms: u64) -> MediaStatus {
        self.hub
            .statuses(self.at(ms))
            .into_iter()
            .find(|s| s.source == source)
            .unwrap()
    }
}

#[test]
fn media_plays_on_air_loops_and_honours_async_delay() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (setup, id) = setup_with(MediaSettings {
        looped: true,
        ..local(&path)
    });
    let mut stage = Stage::new();
    let first = stage.luma(&setup, 0);
    let later = stage.luma(&setup, 550);
    assert!(later > first + 40, "{first} -> {later}");
    let looped = stage.luma(&setup, 1_050);
    assert!(looped < later, "{later} -> {looped}");
    assert_eq!(stage.status(id, 1_250).position_ms, 250);
    assert_eq!(stage.status(id, 1_250).state, MediaState::Playing);
    let mut delayed = setup.clone();
    async_delay(&mut delayed.scenes, id, 500);
    let mut late = Stage::new();
    let held = late.luma(&delayed, 0);
    assert!(late.luma(&delayed, 400).abs_diff(held) < 10);
    assert!(late.luma(&delayed, 1_050) > held + 40);
}

#[test]
fn media_ends_clear_or_on_the_last_frame() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (setup, id) = setup_with(local(&path));
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    assert!(stage.luma(&setup, 950) > 100);
    assert_eq!(stage.luma(&setup, 1_300), 0);
    assert_eq!(stage.status(id, 1_300).state, MediaState::Ended);
    let (kept, kept_id) = setup_with(MediaSettings {
        clear_on_media_end: false,
        ..local(&path)
    });
    let mut stage = Stage::new();
    stage.luma(&kept, 0);
    assert!(stage.luma(&kept, 1_300) > 100);
    assert_eq!(stage.status(kept_id, 1_300).state, MediaState::Ended);
    stage
        .hub
        .command(kept_id, MediaCommand::Play, stage.at(1_400));
    assert_eq!(stage.status(kept_id, 1_450).state, MediaState::Playing);
    assert_eq!(stage.status(kept_id, 1_450).position_ms, 50);
}

/// A setup whose program shows the media in its first scene and nothing in a second one.
fn two_scenes(settings: MediaSettings) -> (Setup, SourceId, SceneId, SceneId) {
    let (mut setup, id) = setup_with(settings);
    let first = setup.scenes.program;
    let second = setup.scenes.add_scene("Otra");
    (setup, id, first, second)
}

#[test]
fn media_restarts_each_time_it_goes_on_air_and_stops_when_it_leaves() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (mut setup, id, first, second) = two_scenes(local(&path));
    setup.scenes.set_program(second).unwrap();
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    assert_eq!(stage.status(id, 0).state, MediaState::Stopped);
    setup.scenes.set_program(first).unwrap();
    stage.luma(&setup, 100);
    assert_eq!(stage.status(id, 400).position_ms, 300);
    setup.scenes.set_program(second).unwrap();
    stage.luma(&setup, 500);
    assert_eq!(stage.status(id, 500).state, MediaState::Stopped);
    setup.scenes.set_program(first).unwrap();
    stage.luma(&setup, 700);
    assert_eq!(stage.status(id, 800).position_ms, 100);
    setup.scenes.add_reference(second, id).unwrap();
    setup.scenes.set_program(second).unwrap();
    stage.luma(&setup, 850);
    assert_eq!(stage.status(id, 900).position_ms, 200);
}

#[test]
fn media_without_restart_plays_off_air_and_carries_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (mut setup, id, first, second) = two_scenes(MediaSettings {
        restart_on_activate: false,
        close_when_inactive: true,
        ..local(&path)
    });
    setup.scenes.set_program(second).unwrap();
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    assert_eq!(stage.status(id, 300).state, MediaState::Playing);
    setup.scenes.set_program(first).unwrap();
    stage.luma(&setup, 400);
    assert_eq!(stage.status(id, 400).position_ms, 400);
    let (mut closing, closing_id, first, second) = two_scenes(MediaSettings {
        close_when_inactive: true,
        ..local(&path)
    });
    let mut stage = Stage::new();
    stage.luma(&closing, 0);
    closing.scenes.set_program(second).unwrap();
    stage.luma(&closing, 200);
    assert_eq!(stage.status(closing_id, 200).duration_ms, None);
    closing.scenes.set_program(first).unwrap();
    stage.luma(&closing, 300);
    assert_eq!(stage.status(closing_id, 300).duration_ms, Some(1_000));
}

#[test]
fn playback_controls_pause_seek_stop_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (setup, id) = setup_with(local(&path));
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    stage
        .hub
        .command(id, MediaCommand::PlayPause, stage.at(200));
    assert_eq!(stage.status(id, 600).state, MediaState::Paused);
    assert_eq!(stage.status(id, 600).position_ms, 200);
    stage
        .hub
        .command(id, MediaCommand::Seek { ms: 700 }, stage.at(600));
    assert!(stage.luma(&setup, 600) > 120);
    stage.hub.command(id, MediaCommand::Play, stage.at(650));
    assert_eq!(stage.status(id, 700).position_ms, 750);
    stage.hub.command(id, MediaCommand::Pause, stage.at(700));
    stage.hub.command(id, MediaCommand::Stop, stage.at(700));
    assert_eq!(stage.luma(&setup, 710), 0);
    assert_eq!(stage.status(id, 710).state, MediaState::Stopped);
    stage.hub.command(id, MediaCommand::Restart, stage.at(800));
    assert_eq!(stage.status(id, 900).position_ms, 100);
    stage.hub.command(id, MediaCommand::Next, stage.at(900));
    assert!(
        !stage
            .hub
            .command(SourceId::new(), MediaCommand::Play, stage.at(900))
    );
}

#[test]
fn hotkeys_act_only_on_showing_sources_and_only_when_they_change_something() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let (mut setup, id, first, second) = two_scenes(local(&path));
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    stage.hub.hotkey(id, SourceHotkey::MediaPlay, stage.at(100));
    stage.hub.hotkey(id, SourceHotkey::SlideNext, stage.at(100));
    assert_eq!(stage.status(id, 100).position_ms, 100);
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaPause, stage.at(100));
    assert_eq!(stage.status(id, 200).state, MediaState::Paused);
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaPause, stage.at(200));
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaPlayPause, stage.at(200));
    assert_eq!(stage.status(id, 300).position_ms, 200);
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaRestart, stage.at(300));
    assert_eq!(stage.status(id, 400).position_ms, 100);
    stage.hub.hotkey(id, SourceHotkey::MediaStop, stage.at(400));
    assert_eq!(stage.status(id, 400).state, MediaState::Stopped);
    setup.scenes.set_program(second).unwrap();
    stage.luma(&setup, 450);
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaRestart, stage.at(500));
    assert_eq!(stage.status(id, 500).state, MediaState::Stopped);
    setup.scenes.set_preview(Some(first)).unwrap();
    stage.luma(&setup, 550);
    stage
        .hub
        .hotkey(id, SourceHotkey::MediaRestart, stage.at(600));
    assert_eq!(stage.status(id, 600).state, MediaState::Playing);
}

#[test]
fn media_audio_follows_the_same_clock_loops_without_gaps_and_slows_down() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sonido.wav");
    media_files::sound(&path);
    let drained = |settings: MediaSettings, until_ms: u64| {
        let (setup, _) = setup_with(settings);
        let hub = MediaHub::default();
        let start = Instant::now();
        hub.sync(&setup.scenes, start);
        let deadline = Instant::now() + Duration::from_secs(10);
        while hub.statuses(start).iter().all(|s| s.duration_ms.is_none()) {
            assert!(Instant::now() < deadline, "the file never opened");
            thread::sleep(Duration::from_millis(5));
        }
        let mut total = 0;
        let mut ms = 0;
        while ms <= until_ms {
            let at = start + Duration::from_millis(ms);
            hub.sync(&setup.scenes, at);
            for (_, block) in hub.audio(&heard(&setup), at) {
                assert_eq!((block.channels, block.sample_rate), (2, 48_000));
                total += block.samples.len() / 2;
            }
            thread::sleep(Duration::from_millis(5));
            ms += 20;
        }
        total
    };
    let looped = drained(
        MediaSettings {
            looped: true,
            ..local(&path)
        },
        1_500,
    );
    assert!(looped.abs_diff(72_000) < 2_400, "{looped}");
    let once = drained(local(&path), 1_500);
    assert!(once.abs_diff(24_000) < 1_200, "{once}");
    let slow = drained(
        MediaSettings {
            speed_percent: 50,
            ..local(&path)
        },
        1_500,
    );
    assert!(slow.abs_diff(48_000) < 2_400, "{slow}");
    let (setup, _) = setup_with(local(Path::new("/missing.wav")));
    let silent = MediaHub::default();
    silent.sync(&setup.scenes, Instant::now());
    assert!(
        silent
            .audio(&heard(&setup), Instant::now())
            .iter()
            .all(|(_, b)| b.samples.is_empty())
    );
}

#[test]
fn broken_files_report_an_error() {
    let (setup, id) = setup_with(local(Path::new("/missing.mp4")));
    let mut stage = Stage::new();
    stage.luma(&setup, 0);
    stage.luma(&setup, 100);
    assert_eq!(stage.status(id, 100).state, MediaState::Error);
}

#[test]
fn the_playback_clock_holds_one_position() {
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let mut clock = PlaybackClock::new(start);
    assert_eq!(
        (clock.state(), clock.position(at(500))),
        (MediaState::Stopped, 0)
    );
    clock.play(at(100));
    clock.play(at(200));
    assert_eq!(clock.position(at(350)), 250);
    clock.pause(at(400));
    clock.pause(at(500));
    assert_eq!(clock.position(at(900)), 300);
    clock.seek(1_000, at(900));
    clock.play(at(1_000));
    assert_eq!(clock.position(at(1_100)), 1_100);
    clock.end(1_200, at(1_200));
    assert_eq!(
        (clock.state(), clock.position(at(2_000))),
        (MediaState::Ended, 1_200)
    );
    clock.pause_at(300, at(2_000));
    assert_eq!(
        (clock.state(), clock.position(at(3_000))),
        (MediaState::Paused, 300)
    );
    clock.restart(at(3_000));
    assert_eq!(clock.position(at(3_010)), 10);
    clock.stop(at(3_100));
    assert_eq!(clock.position(at(4_000)), 0);
    clock.fail(at(4_000));
    assert_eq!(clock.state(), MediaState::Error);
}

#[test]
fn statuses_publish_changes_at_once_and_positions_at_most_four_times_a_second() {
    let start = Instant::now();
    let status = |position_ms, state| MediaStatus {
        source: SourceId(uuid::Uuid::nil()),
        state,
        position_ms,
        duration_ms: Some(1_000),
        slide: None,
    };
    let mut throttle = StatusThrottle::default();
    assert!(
        throttle
            .changed(vec![status(0, MediaState::Playing)], start)
            .is_some()
    );
    assert!(
        throttle
            .changed(vec![status(0, MediaState::Playing)], start)
            .is_none()
    );
    let soon = start + Duration::from_millis(100);
    assert!(
        throttle
            .changed(vec![status(100, MediaState::Playing)], soon)
            .is_none()
    );
    assert!(
        throttle
            .changed(vec![status(100, MediaState::Paused)], soon)
            .is_some()
    );
    let later = soon + Duration::from_millis(300);
    assert!(
        throttle
            .changed(vec![status(400, MediaState::Paused)], later)
            .is_some()
    );
}

#[test]
fn network_inputs_reconnect_after_their_delay() {
    use rollive_desktop::media::{DecodeThread, FeedState};
    use rollive_scene::MediaInput;
    use std::io::Write as _;
    use std::net::TcpListener;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    media_files::video(&path);
    let port = {
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        probe.local_addr().unwrap().port()
    };
    let settings = MediaSettings {
        input: MediaInput::Network {
            url: format!("tcp://127.0.0.1:{port}"),
            format: "yuv4mpegpipe".into(),
            buffering_mb: 0,
            reconnect_delay_sec: 1,
            seekable: false,
            ffmpeg_options: "timeout=500000".into(),
        },
        ..MediaSettings::default()
    };
    let thread = DecodeThread::spawn(settings);
    let deadline = Instant::now() + Duration::from_secs(10);
    while thread.feed().state != FeedState::Failed {
        assert!(Instant::now() < deadline, "never failed");
        thread::sleep(Duration::from_millis(10));
    }
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.write_all(&bytes).unwrap();
    });
    while thread.feed().connection == 0 {
        assert!(Instant::now() < deadline, "never reconnected");
        thread::sleep(Duration::from_millis(10));
    }
    assert!(matches!(
        thread.feed().state,
        FeedState::Open {
            seekable: false,
            ..
        }
    ));
    server.join().unwrap();
    thread.set_looped(true);
}

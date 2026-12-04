use async_delay::async_delay;
use heard::heard;
use rollive_desktop::audio::{Chains, InputTarget, Intake, bus, input_targets, level};
use rollive_media::AudioBlock;
use rollive_scene::{FilterType, SourceId, SourceKind};
use rollive_setup::{Setup, SetupKind, SourceAudio};

#[path = "support/async_delay.rs"]
mod async_delay;
#[path = "support/heard.rs"]
mod heard;

#[test]
fn microphones_and_computer_audio_are_opened() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let scene = setup.scenes.program;
    let mic = SourceKind::AudioInput {
        device_id: "usb".into(),
        downmix: true,
        channel_map: Vec::new(),
    };
    let id = setup.scenes.add_source(scene, "Mic", mic).unwrap();
    setup
        .scenes
        .add_source(scene, "bg", SourceKind::color())
        .unwrap();
    let app = SourceKind::AudioOutput {
        app: Some("Music".into()),
    };
    let music = setup.scenes.add_source(scene, "Música", app).unwrap();
    let other = setup.scenes.add_scene("Otra");
    let off_air = SourceKind::AudioInput {
        device_id: "off".into(),
        downmix: true,
        channel_map: Vec::new(),
    };
    setup.scenes.add_source(other, "Fuera", off_air).unwrap();
    let speakers = SourceKind::AudioDeviceOutput {
        device_id: "default".into(),
        downmix: false,
        channel_map: vec![1, 0],
    };
    let monitor = setup
        .scenes
        .add_source(scene, "Altavoces", speakers)
        .unwrap();
    let device = |direction, id: &str, downmix, map: Vec<i32>| InputTarget::Device {
        direction,
        id: id.into(),
        channels: rollive_capture::ChannelSetup { downmix, map },
    };
    assert_eq!(
        input_targets(&setup, &heard(&setup)),
        [
            (
                id,
                device(
                    rollive_capture::AudioDirection::Input,
                    "usb",
                    true,
                    Vec::new()
                )
            ),
            (music, InputTarget::System(Some("Music".into()))),
            (
                monitor,
                device(
                    rollive_capture::AudioDirection::Output,
                    "default",
                    false,
                    vec![1, 0]
                )
            ),
        ]
    );
}

#[test]
fn chains_apply_filters_then_balance_mono_and_fader() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let mic = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: true,
        channel_map: Vec::new(),
    };
    let a = setup
        .scenes
        .add_source(setup.scenes.program, "Mic", mic)
        .unwrap();
    setup.scenes.add_filter(a, FilterType::Polarity).unwrap();
    setup.audio.sources.insert(
        a,
        SourceAudio {
            mono: true,
            balance: 1.0,
            volume_db: -20.0,
            ..SourceAudio::default()
        },
    );
    let mut chains = Chains::default();
    let out = chains.process(&[(a, vec![0.0, 1.0])], &setup, 48_000);
    assert!(
        out[0].1.iter().all(|s| (s + 0.05).abs() < 1e-4),
        "{:?}",
        out[0].1
    );
    assert_eq!(chains.process(&[], &setup, 48_000).len(), 0);
}

#[test]
fn intake_places_sources_on_the_clock_with_their_sync_offset() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let scene = setup.scenes.program;
    let add = |setup: &mut Setup, name: &str| {
        setup
            .scenes
            .add_source(scene, name, SourceKind::color())
            .unwrap()
    };
    let (early, late) = (add(&mut setup, "a"), add(&mut setup, "b"));
    setup.audio.sources.insert(
        late,
        SourceAudio {
            sync_offset_ms: 1000,
            ..SourceAudio::default()
        },
    );
    let block = |value: f32, channels: u16| AudioBlock {
        samples: vec![value; 1024 * usize::from(channels)],
        channels,
        sample_rate: 48_000,
    };
    let mut intake = Intake::new(48_000);
    intake.push(
        &[(early, block(0.5, 2)), (late, block(0.25, 2))],
        &setup,
        1024,
    );
    let first = intake.tick(1024);
    let of = |ticks: &[(SourceId, Vec<f32>)], id| {
        ticks.iter().find(|(s, _)| *s == id).unwrap().1.clone()
    };
    assert_eq!(of(&first, early), vec![0.5; 2048]);
    assert_eq!(of(&first, late), vec![0.0; 2048]);
    intake.push(&[(late, block(0.25, 2))], &setup, 49_024 - 48_000);
    assert_eq!(of(&intake.tick(49_024), late), vec![0.25; 2048]);
    setup.scenes.sources.retain(|s| s.id != early);
    intake.push(&[], &setup, 50_048);
    assert_eq!(intake.tick(50_048).len(), 1);
}

#[test]
fn intake_delays_audio_like_the_async_video_delay() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let scene = setup.scenes.program;
    let cam = setup
        .scenes
        .add_source(scene, "cam", SourceKind::color())
        .unwrap();
    async_delay(&mut setup.scenes, cam, 1000);
    let block = AudioBlock {
        samples: vec![0.5; 2048],
        channels: 2,
        sample_rate: 48_000,
    };
    let mut intake = Intake::new(48_000);
    intake.push(&[(cam, block)], &setup, 1024);
    assert_eq!(intake.tick(1024)[0].1, vec![0.0; 2048]);
    assert_eq!(intake.tick(49_024)[0].1, vec![0.5; 2048]);
}

#[test]
fn buses_pick_sources_and_levels_read_them() {
    let (a, b) = (SourceId::new(), SourceId::new());
    let processed = [(a, vec![0.5, 0.5]), (b, vec![0.25, 0.25])];
    assert_eq!(bus(&processed, |id| id == b), [0.25, 0.25]);
    assert_eq!(bus(&processed, |_| true), [0.75, 0.75]);
    assert!(level(a, &processed[0].1, [1.0, 0.0], false).peak_db[0] < 0.0);
    assert_eq!(
        level(a, &processed[0].1, [1.0, 0.0], true).input_peak_db,
        [0.0, rollive_audio::SILENCE_DB]
    );
    assert_eq!(
        level(a, &[], [0.0; 2], false).peak_db,
        [rollive_audio::SILENCE_DB; 2]
    );
}

#[test]
fn push_keys_silence_per_source_with_their_delays() {
    use std::time::{Duration, Instant};

    use rollive_desktop::audio::{Push, TalkHandle};
    use rollive_setup::PushKey;

    let (mic, other) = (SourceId::new(), SourceId::new());
    let talk = TalkHandle::default();
    let now = Instant::now();
    let ms = |n| now + Duration::from_millis(n);
    let key = PushKey {
        enabled: true,
        delay_ms: 200,
    };
    let ptt = SourceAudio {
        push_to_talk: key,
        ..SourceAudio::default()
    };
    assert!(!talk.silenced(mic, &SourceAudio::default(), now));
    assert!(talk.silenced(mic, &ptt, now));
    talk.set(Push::Talk, Some(mic), true);
    assert!(!talk.silenced(mic, &ptt, ms(10)));
    assert!(talk.silenced(other, &ptt, ms(10)));
    talk.set(Push::Talk, Some(mic), false);
    assert!(!talk.silenced(mic, &ptt, ms(100)));
    assert!(talk.silenced(mic, &ptt, ms(300)));
    talk.set(Push::Talk, None, true);
    assert!(!talk.silenced(other, &ptt, ms(400)));
    talk.set(Push::Talk, None, false);
    let ptm = SourceAudio {
        push_to_mute: key,
        ..SourceAudio::default()
    };
    assert!(!talk.silenced(mic, &ptm, ms(500)));
    talk.set(Push::Mute, Some(mic), true);
    assert!(talk.silenced(mic, &ptm, ms(510)));
    talk.set(Push::Mute, Some(mic), false);
    assert!(talk.silenced(mic, &ptm, ms(600)));
    assert!(!talk.silenced(mic, &ptm, ms(800)));
    let both = SourceAudio {
        push_to_talk: key,
        push_to_mute: key,
        ..SourceAudio::default()
    };
    talk.set(Push::Talk, Some(mic), true);
    talk.set(Push::Mute, Some(mic), true);
    assert!(talk.silenced(mic, &both, ms(900)));
}

#[test]
fn monitored_sources_stay_off_tracks_that_also_capture_the_monitor_device() {
    use rollive_desktop::audio::monitor_echo;
    use rollive_setup::Monitoring;

    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let scene = setup.scenes.program;
    let speakers = SourceKind::AudioDeviceOutput {
        device_id: "default".into(),
        downmix: false,
        channel_map: Vec::new(),
    };
    let capture = setup
        .scenes
        .add_source(scene, "Altavoces", speakers)
        .unwrap();
    let mic = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: true,
        channel_map: Vec::new(),
    };
    let voice = setup.scenes.add_source(scene, "Mic", mic).unwrap();
    setup.audio.sources.insert(
        capture,
        SourceAudio {
            tracks: 0b01,
            ..SourceAudio::default()
        },
    );
    let echo = monitor_echo(&setup, "");
    assert_eq!(echo.tracks, 0b01);
    assert!(!echo.allows(voice, true, 0));
    assert!(echo.allows(voice, true, 1));
    assert!(echo.allows(voice, false, 0));
    assert!(echo.allows(capture, true, 0));
    assert_eq!(monitor_echo(&setup, "usb").tracks, 0);
    setup.audio.sources.get_mut(&capture).unwrap().muted = true;
    assert_eq!(monitor_echo(&setup, "").tracks, 0);
    let muted = setup.audio.sources.get_mut(&capture).unwrap();
    muted.muted = false;
    muted.volume_db = rollive_audio::FADER_FLOOR_DB;
    assert_eq!(monitor_echo(&setup, "").tracks, 0);
    let only = setup.audio.sources.get_mut(&capture).unwrap();
    only.volume_db = 0.0;
    only.monitoring = Monitoring::MonitorOnly;
    assert_eq!(monitor_echo(&setup, "default").tracks, 0);
}

#[test]
fn both_scenes_are_heard_during_a_transition() {
    use rollive_desktop::audio::on_air;
    use rollive_desktop::transition::TransitionAudio;
    use rollive_scene::SourceKind;

    let mut setup = rollive_setup::Setup::new("A", rollive_setup::SetupKind::Stream, "Uno");
    let a = setup.scenes.program;
    let b = setup.scenes.add_scene("Dos");
    let music = setup
        .scenes
        .add_source(a, "Música", SourceKind::color())
        .unwrap();
    let shared = setup
        .scenes
        .add_source(a, "Micro", SourceKind::color())
        .unwrap();
    setup.scenes.add_reference(b, shared).unwrap();
    assert_eq!(on_air(&setup, None), [(music, 1.0), (shared, 1.0)]);
    let halfway = TransitionAudio {
        from: Some(a),
        to: Some(b),
        gains: (0.5, 0.5),
        stinger: None,
    };
    assert_eq!(
        on_air(&setup, Some(&halfway)),
        [(music, 0.5), (shared, 1.0)]
    );
    let to_black = TransitionAudio {
        to: None,
        gains: (0.25, 0.75),
        ..halfway
    };
    assert_eq!(
        on_air(&setup, Some(&to_black)),
        [(music, 0.25), (shared, 0.25)]
    );
    setup.scenes.black = true;
    assert_eq!(on_air(&setup, None), []);
}

fn monitor_filter(device: &str) -> rollive_scene::FilterKind {
    rollive_scene::FilterKind::Monitor {
        device: device.into(),
        volume: rollive_scene::FilterKind::MONITOR_MAX_VOLUME,
    }
}

fn microphone(setup: &mut Setup) -> SourceId {
    let mic = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: true,
        channel_map: Vec::new(),
    };
    setup
        .scenes
        .add_source(setup.scenes.program, "Mic", mic)
        .unwrap()
}

#[test]
fn monitor_filters_hear_the_chain_above_them_before_the_fader_and_mute() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let mic = microphone(&mut setup);
    let above = setup.scenes.push_filter(mic, monitor_filter("a")).unwrap();
    setup.scenes.add_filter(mic, FilterType::Polarity).unwrap();
    let below = setup.scenes.push_filter(mic, monitor_filter("b")).unwrap();
    setup.audio.sources.insert(
        mic,
        SourceAudio {
            muted: true,
            volume_db: -20.0,
            balance: 1.0,
            ..SourceAudio::default()
        },
    );
    let mut chains = Chains::default();
    let out = chains.process(&[(mic, vec![0.5, 0.25])], &setup, 48_000);
    assert_eq!(out[0].1, [0.0, 0.0]);
    let mut taps: Vec<_> = chains
        .taps()
        .map(|t| (t.filter, t.device.to_string(), t.stereo.to_vec()))
        .collect();
    taps.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        taps,
        [
            (above, "a".to_string(), vec![0.5, 0.25]),
            (below, "b".to_string(), vec![-0.5, -0.25]),
        ]
    );
}

#[test]
fn opening_a_device_retries_with_a_growing_wait_up_to_five_seconds() {
    use std::time::{Duration, Instant};

    use rollive_desktop::audio::OpenRetry;

    let start = Instant::now();
    let mut retry = OpenRetry::default();
    assert!(retry.due(start));
    assert_eq!(retry.wait(), Duration::ZERO);
    retry.failed(start);
    assert_eq!(retry.wait(), Duration::from_millis(250));
    assert!(!retry.due(start + Duration::from_millis(249)));
    assert!(retry.due(start + Duration::from_millis(250)));
    for _ in 0..10 {
        retry.failed(start);
    }
    assert_eq!(retry.wait(), Duration::from_secs(5));
    assert!(!retry.due(start + Duration::from_millis(4999)));
}

#[test]
fn a_missing_monitor_device_is_retried_only_once_its_wait_is_over() {
    use std::time::{Duration, Instant};

    use rollive_desktop::audio::Monitor;

    let missing = "rollive-missing-device";
    let start = Instant::now();
    let mut monitor = Monitor::default();
    monitor.sync_at(missing, true, start);
    assert!(!monitor.is_open());
    assert_eq!(monitor.retry().wait(), Duration::from_millis(250));
    monitor.sync_at(missing, true, start + Duration::from_millis(100));
    assert_eq!(monitor.retry().wait(), Duration::from_millis(250));
    monitor.sync_at(missing, true, start + Duration::from_millis(300));
    assert_eq!(monitor.retry().wait(), Duration::from_millis(500));
    monitor.sync_at(
        "rollive-other-missing",
        true,
        start + Duration::from_millis(301),
    );
    assert_eq!(monitor.retry().wait(), Duration::from_millis(250));
    monitor.sync(missing, false);
    assert_eq!(monitor.retry().wait(), Duration::ZERO);
    monitor.play(&[0.5, 0.5], 48_000);
    assert!(!monitor.is_open());
}

#[test]
fn a_missing_input_opens_off_the_mix_and_is_retried_with_a_growing_wait() {
    use std::time::{Duration, Instant};

    use rollive_capture::{AudioDirection, ChannelSetup};
    use rollive_desktop::audio::Inputs;

    let id = SourceId::new();
    let targets = [(
        id,
        InputTarget::Device {
            direction: AudioDirection::Input,
            id: "rollive-missing-device".into(),
            channels: ChannelSetup::default(),
        },
    )];
    let settle = |inputs: &mut Inputs, now: Instant, wait: Duration| {
        for _ in 0..500 {
            inputs.sync_at(&targets, now);
            if inputs.retry(id).wait() == wait {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the open attempt never finished");
    };
    let start = Instant::now();
    let mut inputs = Inputs::default();
    settle(&mut inputs, start, Duration::from_millis(250));
    assert!(!inputs.is_open(id));
    inputs.sync_at(&targets, start + Duration::from_millis(100));
    assert_eq!(inputs.retry(id).wait(), Duration::from_millis(250));
    settle(
        &mut inputs,
        start + Duration::from_millis(300),
        Duration::from_millis(500),
    );
    inputs.sync(&[]);
    assert_eq!(inputs.retry(id).wait(), Duration::ZERO);
    assert_eq!(inputs.drain().len(), 0);
}

#[test]
fn filter_monitors_follow_the_filters_that_tap() {
    use rollive_audio::Tap;
    use rollive_desktop::audio::FilterMonitors;
    use rollive_scene::FilterId;

    let (a, b) = (FilterId::new(), FilterId::new());
    let tap = |filter| Tap {
        filter,
        device: "rollive-missing-device",
        stereo: &[0.5, 0.5],
    };
    let mut monitors = FilterMonitors::default();
    monitors.play([tap(a), tap(b)], 48_000);
    let open: Vec<FilterId> = monitors.filters().collect();
    assert!(open.len() == 2 && open.contains(&a) && open.contains(&b));
    monitors.play([tap(b)], 48_000);
    assert_eq!(monitors.filters().collect::<Vec<_>>(), [b]);
    monitors.clear();
    assert_eq!(monitors.filters().count(), 0);
}

#[test]
fn sources_with_a_monitor_filter_stay_off_tracks_that_capture_its_device() {
    use rollive_desktop::audio::{monitor_echo, on_output_track};

    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let headphones = SourceKind::AudioDeviceOutput {
        device_id: "headphones".into(),
        downmix: false,
        channel_map: Vec::new(),
    };
    let capture = setup
        .scenes
        .add_source(setup.scenes.program, "Auriculares", headphones)
        .unwrap();
    setup.audio.sources.insert(
        capture,
        SourceAudio {
            tracks: 0b01,
            ..SourceAudio::default()
        },
    );
    let mic = microphone(&mut setup);
    let filter = setup
        .scenes
        .push_filter(mic, monitor_filter("headphones"))
        .unwrap();
    let echo = monitor_echo(&setup, "");
    assert_eq!(echo.tracks, 0);
    assert_eq!(echo.filters, [(mic, 0b01)]);
    assert_eq!(echo.captures, [capture]);
    assert!(!echo.allows(mic, false, 0));
    assert!(echo.allows(mic, false, 1));
    assert!(echo.allows(capture, false, 0));
    assert!(!on_output_track(&setup.audio, &echo, mic, 0));
    assert!(on_output_track(&setup.audio, &echo, capture, 0));
    let global = monitor_echo(&setup, "headphones");
    assert_eq!(global.tracks, 0b01);
    assert_eq!(global.captures, [capture]);
    let source = setup.scenes.source(mic).unwrap();
    let mut off = source.filters[0].clone();
    assert_eq!(off.id, filter);
    off.enabled = false;
    setup.scenes.update_filter(mic, off).unwrap();
    let echo = monitor_echo(&setup, "");
    assert!(echo.filters.is_empty() && echo.captures.is_empty());
    assert!(echo.allows(mic, false, 0));
}

use std::thread;
use std::time::{Duration, Instant};

use rollive_desktop::audio::{bus, monitor_echo, on_monitor, on_output_track, with_stinger};
use rollive_desktop::preview::{
    PreviewHandle, PreviewLayout, StingerFit, Switch, SwitchStep, SwitchSteps, plan,
};
use rollive_desktop::transition::{
    ActiveTransition, ChosenTransition, PRELOAD_BUDGET_BYTES, PreloadedClip, StingerClip,
    StingerFrame, StingerTextures, TBAR_STEPS, TbarRelease, TransitionFrame, TransitionMode,
    TransitionRequest, audio_mix, effect, progress, smoothstep, tbar_release, tbar_t, torque,
    unreadable_stingers,
};
use rollive_render::{Canvas, ItemFades, TransitionEffect};
use rollive_scene::{
    AudioFadeStyle, Easing, FadeToColorSettings, LumaImage, LumaWipeSettings, MatteLayout,
    MediaSettings, Monitoring, MoveSettings, SceneCommand, SceneId, SceneTransition, SlideSettings,
    SourceId, SourceKind, SourceSize, StingerSettings, SwipeSettings, TrackMatte,
    TransitionDirection, TransitionKind, TransitionPoint, lerp,
};
use rollive_setup::{QuickTransition, Setup, SetupKind};

#[path = "support/media_files.rs"]
mod media_files;
#[path = "support/muxed_clip.rs"]
mod muxed_clip;

const POLL: Duration = Duration::from_millis(10);
const POLL_ROUNDS: usize = 300;
const PRELOAD_WAIT: Duration = Duration::from_secs(10);

fn cut() -> ChosenTransition {
    ChosenTransition {
        id: None,
        kind: TransitionKind::Cut,
        duration_ms: 0,
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn chosen(kind: TransitionKind, duration_ms: u32) -> ChosenTransition {
    ChosenTransition {
        id: None,
        kind,
        duration_ms,
    }
}

fn frame(kind: TransitionKind, t: f32) -> TransitionFrame {
    TransitionFrame {
        kind,
        t,
        stinger: None,
    }
}

fn textures() -> StingerTextures {
    StingerTextures {
        clip: SourceId::new(),
        matte: SourceId::new(),
    }
}

fn stinger(path: &str) -> StingerSettings {
    StingerSettings {
        path: path.into(),
        point: TransitionPoint::Ms(500),
        ..StingerSettings::default()
    }
}

#[test]
fn curves_follow_their_formulas() {
    let cubic = Easing::CUBIC_IN_OUT;
    assert!(close(cubic.apply(0.25), 0.0625));
    assert!(close(cubic.apply(0.75), 0.9375));
    assert!(close(smoothstep(0.0, 0.5, 0.25), 0.5));
    assert!(close(smoothstep(0.0, 0.5, 0.6), 1.0));
    assert!(close(smoothstep(0.5, 1.0, 0.25), 0.0));
    assert!(close(smoothstep(0.0, 0.0, 0.0), 0.0));
    assert!(close(lerp(2.0, 4.0, 0.5), 3.0));
}

#[test]
fn cut_never_animates_and_the_others_run_their_duration() {
    assert_eq!(progress(&chosen(TransitionKind::Cut, 300), None, 0), None);
    let fade = chosen(TransitionKind::Fade, 400);
    assert_eq!(progress(&fade, None, 100), Some(0.25));
    assert_eq!(progress(&fade, None, 400), None);
    let swipe = chosen(TransitionKind::Swipe(SwipeSettings::default()), 1000);
    assert_eq!(progress(&swipe, None, 500), Some(0.5));
    let stinger = chosen(TransitionKind::Stinger(StingerSettings::default()), 300);
    assert_eq!(progress(&stinger, None, 0), None);
    assert_eq!(progress(&stinger, Some(1000), 250), Some(0.25));
    assert_eq!(progress(&stinger, Some(1000), 1000), None);
}

#[test]
fn audio_mixes_both_scenes_per_kind() {
    assert_eq!(audio_mix(&TransitionKind::Cut, 0.3, 0.5), (0.0, 1.0));
    assert_eq!(audio_mix(&TransitionKind::Fade, 0.5, 0.5), (0.5, 0.5));
    let luma = TransitionKind::LumaWipe(LumaWipeSettings::default());
    assert_eq!(audio_mix(&luma, 0.25, 0.5), (0.75, 0.25));
    let moving = TransitionKind::Move(MoveSettings::default());
    assert_eq!(audio_mix(&moving, 0.3, 0.5), (0.7, 0.3));
    let (a, b) = audio_mix(&TransitionKind::Slide(SlideSettings::default()), 0.25, 0.5);
    assert!(close(a, 0.9375) && close(b, 0.0625));
    let (a, b) = audio_mix(&TransitionKind::Swipe(SwipeSettings::default()), 0.75, 0.5);
    assert!(close(a, 0.0625) && close(b, 0.9375));
    let to_color = TransitionKind::FadeToColor(FadeToColorSettings::default());
    let (a, b) = audio_mix(&to_color, 0.5, 0.5);
    assert!(close(a, 0.0) && close(b, 0.0), "silent at the switch point");
    let (a, b) = audio_mix(&to_color, 1.0, 0.5);
    assert!(close(a, 0.0) && close(b, 1.0));
    let fade_in_out = TransitionKind::Stinger(StingerSettings::default());
    let (a, b) = audio_mix(&fade_in_out, 0.25, 0.5);
    assert!(close(a, 0.5) && close(b, 0.0));
    let (a, b) = audio_mix(&fade_in_out, 0.75, 0.5);
    assert!(close(a, 0.0) && close(b, 0.5));
    let cross = TransitionKind::Stinger(StingerSettings {
        audio_fade: AudioFadeStyle::CrossFade,
        ..StingerSettings::default()
    });
    assert_eq!(audio_mix(&cross, 0.25, 0.5), (0.75, 0.25));
}

#[test]
fn effects_carry_each_kind_with_its_curve() {
    let tex = textures();
    assert_eq!(effect(&frame(TransitionKind::Cut, 0.5), tex), None);
    let moving = TransitionKind::Move(MoveSettings::default());
    assert_eq!(effect(&frame(moving, 0.5), tex), None);
    assert_eq!(
        effect(&frame(TransitionKind::Fade, 0.3), tex),
        Some(TransitionEffect::Fade { t: 0.3 })
    );
    let swipe = SwipeSettings {
        direction: TransitionDirection::Right,
        swipe_in: false,
    };
    assert_eq!(
        effect(&frame(TransitionKind::Swipe(swipe), 0.5), tex),
        Some(TransitionEffect::Swipe {
            offset: (-0.5, 0.0),
            incoming_on_top: false,
        })
    );
    let swipe_in = SwipeSettings {
        direction: TransitionDirection::Up,
        swipe_in: true,
    };
    assert_eq!(
        effect(&frame(TransitionKind::Swipe(swipe_in), 0.25), tex),
        Some(TransitionEffect::Swipe {
            offset: (0.0, -0.9375),
            incoming_on_top: true,
        })
    );
    let slide = SlideSettings {
        direction: TransitionDirection::Down,
    };
    assert_eq!(
        effect(&frame(TransitionKind::Slide(slide), 0.5), tex),
        Some(TransitionEffect::Slide {
            outgoing: (0.0, -0.5),
            incoming: (0.0, -0.5),
        })
    );
    let color = FadeToColorSettings::default();
    let half = effect(&frame(TransitionKind::FadeToColor(color), 0.25), tex);
    assert_eq!(
        half,
        Some(TransitionEffect::FadeToColor {
            rgba: color.rgba,
            amount: 0.5,
            incoming: false,
        })
    );
    let after = effect(&frame(TransitionKind::FadeToColor(color), 0.75), tex);
    assert!(matches!(
        after,
        Some(TransitionEffect::FadeToColor { incoming: true, amount, .. }) if close(amount, 0.5)
    ));
    let luma = LumaWipeSettings {
        image: LumaImage::Clock,
        softness: 0.2,
        invert: true,
    };
    assert_eq!(
        effect(&frame(TransitionKind::LumaWipe(luma), 0.4), tex),
        Some(TransitionEffect::LumaWipe {
            image: LumaImage::Clock,
            progress: 0.4,
            softness: 0.2,
            invert: true,
        })
    );
}

#[test]
fn a_stinger_blends_by_its_matte_or_shows_one_scene_at_a_time() {
    let tex = textures();
    let plain = TransitionFrame {
        kind: TransitionKind::Stinger(StingerSettings::default()),
        t: 0.6,
        stinger: Some(StingerFrame {
            at_ms: 600,
            point: 0.5,
        }),
    };
    assert_eq!(effect(&plain, tex), None);
    assert_eq!(plain.shows_incoming_only(), Some(true));
    let matte = |layout, invert| {
        let settings = StingerSettings {
            matte: Some(TrackMatte {
                layout,
                path: String::new(),
                invert,
            }),
            ..StingerSettings::default()
        };
        TransitionFrame {
            kind: TransitionKind::Stinger(settings),
            ..plain.clone()
        }
    };
    let cases = [
        (MatteLayout::Horizontal, tex.clip, [0.5, 0.0, 0.5, 1.0]),
        (MatteLayout::Vertical, tex.clip, [0.0, 0.5, 1.0, 0.5]),
        (MatteLayout::SeparateFile, tex.matte, [0.0, 0.0, 1.0, 1.0]),
        (MatteLayout::Mask, tex.clip, [0.0, 0.0, 1.0, 1.0]),
    ];
    for (layout, source, region) in cases {
        let framed = matte(layout, true);
        assert_eq!(framed.shows_incoming_only(), None);
        assert_eq!(
            effect(&framed, tex),
            Some(TransitionEffect::Matte {
                matte: source,
                region,
                invert: true,
            })
        );
    }
}

fn three_scenes() -> (Setup, SceneId, SceneId, SceneId) {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let a = setup.scenes.program;
    let add = |setup: &mut Setup, name: &str| {
        let command = SceneCommand::AddScene {
            name: name.into(),
            items: Vec::new(),
        };
        setup.scenes.apply(command).unwrap();
        setup.scenes.scenes.last().unwrap().id
    };
    let (b, c) = (add(&mut setup, "Dos"), add(&mut setup, "Tres"));
    (setup, a, b, c)
}

#[test]
fn a_scene_override_wins_unless_a_quick_transition_runs() {
    let (mut setup, _, b, _) = three_scenes();
    let luma = setup
        .transitions
        .add(
            "Pausa",
            TransitionKind::LumaWipe(LumaWipeSettings::default()),
        )
        .unwrap();
    setup
        .scenes
        .apply(SceneCommand::SetSceneTransition {
            scene: b,
            transition: Some(SceneTransition {
                id: luma,
                duration_ms: 1000,
            }),
        })
        .unwrap();
    let over = ChosenTransition::choose(&setup, Some(b), None);
    assert_eq!((over.id, over.duration_ms), (Some(luma), 1000));
    let current = ChosenTransition::choose(&setup, None, None);
    assert_eq!(current.kind, TransitionKind::Fade);
    assert_eq!(current.duration_ms, 300);
    let cut = setup.transitions.quick[0];
    let quick = ChosenTransition::choose(&setup, Some(b), Some(&cut));
    assert_eq!(quick.kind, TransitionKind::Cut);
    let orphan = QuickTransition::new(rollive_scene::TransitionId::new(), false);
    assert_eq!(
        ChosenTransition::choose(&setup, Some(b), Some(&orphan)).id,
        Some(luma)
    );
}

#[test]
fn the_tbar_never_scrubs_a_cut_or_a_stinger() {
    let (mut setup, _, b, c) = three_scenes();
    let sting = setup
        .transitions
        .add("S", TransitionKind::Stinger(StingerSettings::default()))
        .unwrap();
    setup.transitions.set_current(sting).unwrap();
    assert_eq!(
        ChosenTransition::manual(&setup, b).kind,
        TransitionKind::Fade
    );
    let slide = setup
        .transitions
        .add("D", TransitionKind::Slide(SlideSettings::default()))
        .unwrap();
    setup.transitions.set_current(slide).unwrap();
    assert_eq!(ChosenTransition::manual(&setup, b).id, Some(slide));
    let cut = setup.transitions.built_in(&TransitionKind::Cut).unwrap().id;
    let luma = setup
        .transitions
        .add("L", TransitionKind::LumaWipe(LumaWipeSettings::default()))
        .unwrap();
    let mut over = |scene, id| {
        setup
            .scenes
            .scenes
            .iter_mut()
            .find(|s| s.id == scene)
            .unwrap()
            .transition = Some(SceneTransition::new(id));
    };
    over(b, cut);
    over(c, luma);
    assert_eq!(ChosenTransition::manual(&setup, b).id, Some(slide));
    assert_eq!(ChosenTransition::manual(&setup, c).id, Some(luma));
}

#[test]
fn the_transition_eases_toward_the_tbar_at_a_minimum_speed() {
    use rollive_desktop::transition::{TBAR_MIN_SPEED, TBAR_TORQUE};
    let step = |value, target, seconds| torque(value, target, TBAR_TORQUE, TBAR_MIN_SPEED, seconds);
    assert!(close(step(0.0, 0.5, 0.1), 0.4));
    assert!(close(step(0.5, 0.0, 0.1), 0.1));
    assert!(close(step(0.0, 0.5, 1.0), 0.5), "never passes the bar");
    assert!(close(step(0.5, 0.0, 1.0), 0.0));
    assert!(close(step(0.5, 0.501, 0.1), 0.501));
    assert!(
        close(step(0.5, 0.500_05, 0.0), 0.500_05),
        "close enough snaps"
    );
    assert!(
        close(step(0.0, 0.002, 0.01), 0.0005),
        "slow near the bar, but not slower"
    );
    assert!(close(step(0.002, 0.0, 0.01), 0.0015));
    assert!(close(step(0.3, 0.3, 1.0), 0.3));
}

#[test]
fn tbar_positions_map_to_time_and_release() {
    assert!(close(tbar_t(0), 0.01));
    assert!(close(tbar_t(512), 0.5));
    assert!(close(tbar_t(TBAR_STEPS + 50), 0.99));
    assert_eq!(tbar_release(TBAR_STEPS), TbarRelease::Complete);
    assert_eq!(tbar_release(TBAR_STEPS - 102), TbarRelease::Complete);
    assert_eq!(tbar_release(TBAR_STEPS - 103), TbarRelease::Hold);
    assert_eq!(tbar_release(410), TbarRelease::Hold);
    assert_eq!(tbar_release(51), TbarRelease::Cancel);
    assert_eq!(tbar_release(102), TbarRelease::Cancel);
}

#[test]
fn a_switch_during_a_transition_chains_from_its_destination() {
    let (mut setup, a, b, c) = three_scenes();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    assert!(
        switch
            .advance(&setup, handle.transition(), start, Vec::new)
            .main
            .is_none()
    );
    setup.scenes.program = b;
    let step = switch
        .advance(&setup, handle.transition(), start, Vec::new)
        .main
        .unwrap();
    assert_eq!((step.from, step.to), (Some(a), Some(b)));
    setup.scenes.program = c;
    let later = start + Duration::from_millis(50);
    let step = switch
        .advance(&setup, handle.transition(), later, Vec::new)
        .main
        .unwrap();
    assert_eq!(step.from, Some(b));
    assert!(
        switch
            .advance(
                &setup,
                handle.transition(),
                later + Duration::from_secs(5),
                Vec::new
            )
            .main
            .is_none()
    );
    assert!(!handle.transition().transitioning());
    assert!(handle.transition().set_transitioning(true));
    assert!(!handle.transition().set_transitioning(true));
    assert!(handle.transition().transitioning());
}

#[test]
fn requests_pick_quick_manual_and_cancelled_switches() {
    let (mut setup, a, b, _) = three_scenes();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    handle
        .transition()
        .request_transition(TransitionRequest::Use(cut()));
    assert!(
        switch
            .advance(&setup, handle.transition(), start, Vec::new)
            .main
            .is_none()
    );
    assert!(
        handle.transition().take_request().is_some(),
        "kept until a change"
    );
    handle
        .transition()
        .request_transition(TransitionRequest::Use(cut()));
    setup.scenes.program = b;
    assert!(
        switch
            .advance(&setup, handle.transition(), start, Vec::new)
            .main
            .is_none()
    );
    let fade = chosen(TransitionKind::Fade, 300);
    handle
        .transition()
        .request_transition(TransitionRequest::Manual(fade));
    handle.transition().set_manual(Some(0.4));
    setup.scenes.program = a;
    let much_later = start + Duration::from_secs(60);
    let step = switch
        .advance(&setup, handle.transition(), much_later, Vec::new)
        .main
        .unwrap();
    assert!(
        close(step.frame.t, 0.0),
        "a manual switch eases in from the start"
    );
    let eased = switch
        .advance(
            &setup,
            handle.transition(),
            much_later + Duration::from_millis(50),
            Vec::new,
        )
        .main;
    assert!(close(eased.unwrap().frame.t, 0.16));
    let settled = switch
        .advance(
            &setup,
            handle.transition(),
            much_later + Duration::from_secs(2),
            Vec::new,
        )
        .main;
    assert!(close(settled.unwrap().frame.t, 0.4));
    handle
        .transition()
        .request_transition(TransitionRequest::Cancel);
    setup.scenes.program = b;
    assert!(
        switch
            .advance(&setup, handle.transition(), much_later, Vec::new)
            .main
            .is_none()
    );
    handle
        .transition()
        .request_transition(TransitionRequest::Manual(chosen(TransitionKind::Fade, 300)));
    setup.scenes.program = a;
    assert!(
        switch
            .advance(&setup, handle.transition(), much_later, Vec::new)
            .main
            .is_some()
    );
    handle.transition().set_manual(None);
    assert!(
        switch
            .advance(&setup, handle.transition(), much_later, Vec::new)
            .main
            .is_none()
    );
}

#[test]
fn fade_to_black_switches_to_nothing_and_back() {
    let (mut setup, a, _, _) = three_scenes();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    setup.scenes.black = true;
    let step = switch
        .advance(&setup, handle.transition(), start, Vec::new)
        .main
        .unwrap();
    assert_eq!((step.from, step.to), (Some(a), None));
    setup.scenes.black = false;
    let step = switch
        .advance(&setup, handle.transition(), start, Vec::new)
        .main
        .unwrap();
    assert_eq!((step.from, step.to), (None, Some(a)));
    let fades = ItemFades::default();
    let planned = plan(
        &setup,
        &PreviewLayout::default(),
        true,
        &on_main(step),
        &fades,
    );
    assert_eq!(planned.canvases[0], (Canvas::Outgoing, Vec::new()));
}

#[test]
fn plan_blends_both_pictures_or_shows_one_for_a_stinger() {
    let (mut setup, a, b, _) = three_scenes();
    setup.scenes.program = b;
    let layout = PreviewLayout::default();
    let fades = ItemFades::default();
    let step = |kind, stinger| SwitchStep {
        from: Some(a),
        to: Some(b),
        frame: TransitionFrame {
            kind,
            t: 0.3,
            stinger,
        },
        moved: None,
    };
    let fade = plan(
        &setup,
        &layout,
        true,
        &on_main(step(TransitionKind::Fade, None)),
        &fades,
    );
    let canvases: Vec<_> = fade.canvases.iter().map(|(c, _)| *c).collect();
    assert_eq!(canvases, [Canvas::Outgoing, Canvas::Incoming]);
    let before = StingerFrame {
        at_ms: 100,
        point: 0.5,
    };
    let kind = TransitionKind::Stinger(StingerSettings::default());
    let sting = plan(
        &setup,
        &layout,
        true,
        &on_main(step(kind, Some(before))),
        &fades,
    );
    let canvases: Vec<_> = sting.canvases.iter().map(|(c, _)| *c).collect();
    assert_eq!(canvases, [Canvas::Program]);
}

#[test]
fn stinger_clips_time_their_point_in_ms_or_frames_and_play() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.y4m");
    media_files::video(&path);
    let path = path.to_string_lossy().into_owned();
    let start = Instant::now();
    let mut clip = StingerClip::open(&stinger(&path), start).unwrap();
    assert_eq!(clip.duration_ms(), 1250);
    assert!(close(clip.point(), 0.4));
    let frames = StingerSettings {
        point: TransitionPoint::Frame(5),
        ..stinger(&path)
    };
    assert!(close(
        StingerClip::open(&frames, start).unwrap().point(),
        0.5
    ));
    assert_eq!(clip.settings().path, path);
    clip.play(start);
    let mut shown = false;
    for _ in 0..POLL_ROUNDS {
        let now = Instant::now();
        if clip.pictures(now).0.is_some() {
            shown = true;
            break;
        }
        assert!(clip.audio(now).is_empty(), "the test clip is silent");
        thread::sleep(POLL);
    }
    assert!(shown);
    let missing_matte = StingerSettings {
        matte: Some(TrackMatte {
            layout: MatteLayout::SeparateFile,
            path: "/nope.webm".into(),
            invert: false,
        }),
        ..stinger(&path)
    };
    assert!(StingerClip::open(&missing_matte, start).is_none());
    let sound = dir.path().join("sound.wav");
    media_files::sound(&sound);
    assert!(StingerClip::open(&stinger(&sound.to_string_lossy()), start).is_none());
    let mut transitions = rollive_setup::Transitions::default();
    let good = transitions
        .add("", TransitionKind::Stinger(stinger(&path)))
        .unwrap();
    let bad = transitions
        .add("", TransitionKind::Stinger(stinger("/nope.webm")))
        .unwrap();
    let bad_matte = transitions
        .add("", TransitionKind::Stinger(missing_matte))
        .unwrap();
    let unreadable = unreadable_stingers(&transitions);
    assert!(!unreadable.contains(&good));
    assert_eq!(unreadable, [bad, bad_matte]);
}

#[test]
fn an_unreadable_stinger_switches_without_overlay_and_is_reported() {
    let (mut setup, a, b, _) = three_scenes();
    let id = setup
        .transitions
        .add("", TransitionKind::Stinger(stinger("/nope.webm")))
        .unwrap();
    setup.transitions.set_current(id).unwrap();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    setup.scenes.program = b;
    assert!(
        switch
            .advance(&setup, handle.transition(), start, Vec::new)
            .main
            .is_none()
    );
    assert_eq!(switch.take_unreadable(), Some(id));
    assert_eq!(switch.take_unreadable(), None);
    assert!(handle.transition().mark_unreadable(id));
    assert!(!handle.transition().mark_unreadable(id));
    assert_eq!(handle.transition().unreadable(), [id]);
    let chosen = ChosenTransition::choose(&setup, Some(a), None);
    let mut active =
        ActiveTransition::start(chosen, TransitionMode::Auto { started: start }, None, start);
    assert!(active.unreadable());
    assert_eq!(active.frame(start, None), None);
}

#[test]
fn an_active_stinger_plays_its_clip_and_preloads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.y4m");
    media_files::video(&path);
    let settings = StingerSettings {
        preload: true,
        ..stinger(&path.to_string_lossy())
    };
    let (mut setup, _, b, _) = three_scenes();
    let id = setup
        .transitions
        .add("", TransitionKind::Stinger(settings))
        .unwrap();
    setup.transitions.set_current(id).unwrap();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    setup.scenes.program = b;
    let step = switch
        .advance(&setup, handle.transition(), start, Vec::new)
        .main
        .unwrap();
    let stinger = step.frame.stinger.unwrap();
    assert!(close(stinger.point, 0.4));
    assert_eq!(step.frame.shows_incoming_only(), Some(false));
    let later = start + Duration::from_millis(900);
    let step = switch
        .advance(&setup, handle.transition(), later, Vec::new)
        .main
        .unwrap();
    assert_eq!(step.frame.shows_incoming_only(), Some(true));
    let ended = start + Duration::from_millis(1300);
    assert!(
        switch
            .advance(&setup, handle.transition(), ended, Vec::new)
            .main
            .is_none()
    );
    handle.transition().push_stinger_audio(&[0.5, 0.5]);
    assert_eq!(handle.transition().take_stinger_audio(), [0.5, 0.5]);
    assert_eq!(handle.transition().take_stinger_audio(), Vec::<f32>::new());
}

fn audible(samples: &[f32]) -> bool {
    samples.iter().any(|s| s.abs() > 0.01)
}

/// The stinger's sound on the program and on the monitor, routed by its monitoring.
fn routed(samples: Vec<f32>, monitoring: Monitoring) -> (Vec<f32>, Vec<f32>) {
    let setup = Setup::new("A", SetupKind::Stream, "A");
    let id = SourceId::new();
    let setup = with_stinger(&setup, Some((id, monitoring)));
    let processed = [(id, samples)];
    let echo = monitor_echo(&setup, "");
    let program = bus(&processed, |s| on_output_track(&setup.audio, &echo, s, 0));
    let monitor = bus(&processed, |s| on_monitor(&setup.audio, s));
    (program, monitor)
}

#[test]
fn a_stinger_with_sound_plays_it_on_the_program_and_the_monitor() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.nut");
    muxed_clip::muxed(&path);
    let settings = stinger(&path.to_string_lossy());
    let start = Instant::now();
    let mut clip = StingerClip::open(&settings, start).unwrap();
    clip.play(start);
    let mut sound = Vec::new();
    let mut pictured = false;
    for _ in 0..POLL_ROUNDS {
        let now = Instant::now();
        pictured |= clip.pictures(now).0.is_some();
        sound.extend(clip.audio(now));
        if pictured && audible(&sound) {
            break;
        }
        thread::sleep(POLL);
    }
    assert!(pictured && audible(&sound));
    let (program, monitor) = routed(sound.clone(), Monitoring::Off);
    assert!(audible(&program) && !audible(&monitor));
    let (program, monitor) = routed(sound.clone(), Monitoring::MonitorAndOutput);
    assert!(audible(&program) && audible(&monitor));
    let (program, monitor) = routed(sound, Monitoring::MonitorOnly);
    assert!(!audible(&program) && audible(&monitor));
}

#[test]
fn a_preloaded_stinger_plays_picture_and_sound_from_memory() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.nut");
    muxed_clip::muxed(&path);
    let settings = StingerSettings {
        preload: true,
        ..stinger(&path.to_string_lossy())
    };
    let start = Instant::now();
    let mut clip = StingerClip::open(&settings, start).unwrap();
    let mut copy = loop {
        if let Some(copy) = clip.share() {
            break copy;
        }
        assert!(start.elapsed() < PRELOAD_WAIT, "the clip never preloaded");
        thread::sleep(POLL);
    };
    std::fs::remove_file(&path).unwrap();
    copy.play(start);
    assert!(copy.pictures(start).0.is_some());
    assert!(
        copy.pictures(start).0.is_none(),
        "one picture is shown once"
    );
    let quarter = start + Duration::from_millis(250);
    let sound = copy.audio(quarter);
    assert_eq!(sound.len(), 48_000 / 4 * 2);
    assert!(audible(&sound));
    assert!(copy.pictures(quarter).0.is_some());
    let after = start + Duration::from_secs(2);
    assert_ne!(copy.audio(after).len(), 0);
    assert_eq!(copy.audio(after), Vec::<f32>::new());
    assert!(
        clip.share().is_some(),
        "the memory stays for the next switch"
    );
}

#[test]
fn preloading_decodes_whole_files_within_the_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.nut");
    muxed_clip::muxed(&path);
    let clip = |path: &str| MediaSettings {
        hw_decode: false,
        ..MediaSettings::local(path)
    };
    let path = clip(&path.to_string_lossy());
    let go = std::sync::atomic::AtomicBool::new(false);
    let whole = PreloadedClip::decode(&path, PRELOAD_BUDGET_BYTES, &go).unwrap();
    assert_eq!(whole.frames.len(), 10);
    assert!(whole.frames.windows(2).all(|w| w[0].0 < w[1].0));
    assert!((47_000..=48_000).contains(&whole.audio.len()));
    assert_eq!(whole.bytes(), 10 * 16 * 16 * 4 + whole.audio.len() * 4);
    assert!(PreloadedClip::decode(&path, whole.bytes() - 1, &go).is_none());
    assert!(PreloadedClip::decode(&clip("/nope.webm"), PRELOAD_BUDGET_BYTES, &go).is_none());
    let stop = std::sync::atomic::AtomicBool::new(true);
    assert!(PreloadedClip::decode(&path, PRELOAD_BUDGET_BYTES, &stop).is_none());
}

#[test]
fn a_move_draws_its_planned_items_straight_onto_the_program() {
    let (mut setup, a, b, _) = three_scenes();
    let cam = setup
        .scenes
        .add_source(a, "cam", SourceKind::color())
        .unwrap();
    setup.scenes.add_reference(b, cam).unwrap();
    let corner = setup.scenes.scene(b).unwrap().items[0].id;
    setup
        .scenes
        .edit_item(b, corner, |item| item.transform.x = 1000.0)
        .unwrap();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    let moving = chosen(TransitionKind::Move(MoveSettings::default()), 1000);
    handle
        .transition()
        .request_transition(TransitionRequest::Use(moving));
    setup.scenes.program = b;
    let sizes = || {
        vec![SourceSize {
            source: cam,
            width: 100,
            height: 100,
        }]
    };
    let step = switch
        .advance(&setup, handle.transition(), start, sizes)
        .main
        .unwrap();
    let half = start + Duration::from_millis(500);
    let step_half = switch
        .advance(&setup, handle.transition(), half, Vec::new)
        .main
        .unwrap();
    let moved = step_half.moved.as_ref().unwrap();
    assert_eq!(moved.len(), 1);
    assert!(close(moved[0].item.transform.x, 500.0));
    assert!(close(step.moved.unwrap()[0].item.transform.x, 0.0));
    let fades = ItemFades::default();
    let planned = plan(
        &setup,
        &PreviewLayout::default(),
        true,
        &on_main(step_half.clone()),
        &fades,
    );
    assert_eq!(planned.canvases[0].0, Canvas::Program);
    assert!(close(planned.canvases[0].1[0].transform.x, 500.0));
    let (from, to) = audio_mix(&step_half.frame.kind, step_half.frame.t, 0.5);
    assert!(close(from, 0.5) && close(to, 0.5));
    let ended = start + Duration::from_secs(5);
    assert!(
        switch
            .advance(&setup, handle.transition(), ended, Vec::new)
            .main
            .is_none()
    );
    setup.scenes.program = a;
    handle
        .transition()
        .request_transition(TransitionRequest::Use(cut()));
    let after = switch
        .advance(&setup, handle.transition(), ended, Vec::new)
        .main;
    assert!(after.is_none_or(|step| step.moved.is_none()));
}

fn on_main(step: SwitchStep) -> SwitchSteps {
    SwitchSteps {
        main: Some(step),
        vertical: None,
    }
}

/// Two scenes, each with its vertical one.
fn upright_setup() -> (Setup, [SceneId; 2], [SceneId; 2]) {
    let (mut setup, a, b, _) = three_scenes();
    setup.scenes.create_vertical((1920, 1080), &[]).unwrap();
    let upright = [a, b].map(|id| setup.scenes.programs_with(id).unwrap().vertical.unwrap());
    (setup, [a, b], upright)
}

#[test]
fn linked_canvases_run_one_transition_in_step() {
    let (mut setup, [a, b], [va, vb]) = upright_setup();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    let first = switch.advance(&setup, handle.transition(), start, Vec::new);
    assert!(!first.is_running());

    setup.scenes.set_program(b).unwrap();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    let later = start + Duration::from_millis(120);
    let steps = switch.advance(&setup, handle.transition(), later, Vec::new);
    let (main, vertical) = (steps.main.clone().unwrap(), steps.vertical.clone().unwrap());
    assert_eq!((main.from, main.to), (Some(a), Some(b)));
    assert_eq!((vertical.from, vertical.to), (Some(va), Some(vb)));
    assert_eq!(main.frame, vertical.frame);

    let planned = plan(
        &setup,
        &PreviewLayout::default(),
        true,
        &steps,
        &ItemFades::default(),
    );
    let drawn: Vec<Canvas> = planned.canvases.iter().map(|(canvas, _)| *canvas).collect();
    let blended = [Canvas::VerticalOutgoing, Canvas::VerticalIncoming];
    assert_eq!(drawn[..2], [Canvas::Outgoing, Canvas::Incoming]);
    assert_eq!(drawn[2..], blended);
    assert!(planned.sizes.contains(&(Canvas::Vertical, (1080, 1920))));

    setup.scenes.black = true;
    let dark = switch.advance(&setup, handle.transition(), later, Vec::new);
    assert_eq!(dark.main.unwrap().to, None);
    assert_eq!(dark.vertical.unwrap().to, None);
}

#[test]
fn an_unlinked_switch_leaves_the_other_canvas_transition_running() {
    let (mut setup, [_, b], [va, vb]) = upright_setup();
    setup.scenes.link_vertical(false).unwrap();
    let start = Instant::now();
    let handle = PreviewHandle::default();
    let mut switch = Switch::default();
    switch.advance(&setup, handle.transition(), start, Vec::new);
    setup.scenes.set_program(b).unwrap();
    let steps = switch.advance(&setup, handle.transition(), start, Vec::new);
    assert!(steps.main.is_some() && steps.vertical.is_none());

    setup.scenes.set_program(vb).unwrap();
    let later = start + Duration::from_millis(100);
    let steps = switch.advance(&setup, handle.transition(), later, Vec::new);
    let vertical = steps.vertical.unwrap();
    assert_eq!((vertical.from, vertical.to), (Some(va), Some(vb)));
    assert!(close(vertical.frame.t, 0.0));
    assert!(steps.main.unwrap().frame.t > 0.0);

    setup.scenes.remove_vertical();
    let steps = switch.advance(&setup, handle.transition(), later, Vec::new);
    assert!(steps.main.is_some() && steps.vertical.is_none());
}

#[test]
fn a_stinger_covers_the_vertical_canvas_without_squeezing() {
    let main = StingerFit::new((1920, 1080), (1920, 1080));
    let whole = main.clip_rect(None);
    assert_eq!((whole.x, whole.width, whole.height), (0.0, 1920.0, 1080.0));

    let upright = StingerFit::new((1080, 1920), (1920, 1080));
    let rect = upright.clip_rect(None);
    assert!(close(rect.width / rect.height, 16.0 / 9.0));
    assert!(close(rect.x + rect.width / 2.0, 540.0));
    assert!(close(rect.height, 1920.0));

    let matte = TransitionEffect::Matte {
        matte: SourceId::new(),
        region: [0.5, 0.0, 0.5, 1.0],
        invert: false,
    };
    let TransitionEffect::Matte { region, .. } = upright.crop(matte) else {
        panic!("a matte stays a matte");
    };
    assert!(close(region[0] + region[2] / 2.0, 0.75));
    assert!(close(region[2], 0.5 * 81.0 / 256.0));
    assert!(close(region[3], 1.0));
}

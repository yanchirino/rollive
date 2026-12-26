use std::sync::Arc;

use rollive_desktop::preview::{
    ContentCache, Focus, FrameHandout, IDLE_RATE, Layer, LayerClip, LayerKind, PreviewLayout,
    SwitchSteps, VisibleSources, plan, present_mode, tick_rate,
};
use rollive_render::{Canvas, ItemFades, Present, Rect, compose};
use rollive_scene::SourceKind;
use rollive_setup::{FrameRate, Setup, SetupKind};

const RED: u32 = 0xff00_00ff;

fn layer(kind: LayerKind, x: f32) -> Layer {
    Layer {
        kind,
        x,
        y: 10.0,
        width: 100.0,
        height: 50.0,
        clip: None,
    }
}

fn setup_with_color() -> Setup {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let scene = setup.scenes.program;
    let scenes = &mut setup.scenes;
    scenes
        .add_source(
            scene,
            "bg",
            SourceKind::Color {
                rgba: RED,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
    scenes
        .add_source(
            scene,
            "cam",
            SourceKind::Camera {
                device_id: String::new(),
                format: rollive_scene::CameraFormat::default(),
                buffering: true,
            },
        )
        .unwrap();
    setup
}

#[test]
fn layers_scale_to_physical_pixels_in_order() {
    let layers = [
        layer(LayerKind::Fill { rgba: RED }, 0.0),
        layer(LayerKind::Program, 5.0),
    ];
    let layout = PreviewLayout::from_layers(&layers, 2.0);
    let rect = |x| Rect {
        x,
        y: 20.0,
        width: 200.0,
        height: 100.0,
    };
    assert_eq!(
        layout.layers,
        [
            Present::Fill(RED, rect(0.0)),
            Present::Canvas(Canvas::Program, rect(10.0), None)
        ]
    );
    assert!(layout.shows(Canvas::Program));
    assert!(!layout.shows(Canvas::Preview));
}

#[test]
fn a_clipped_layer_scales_its_clip_too() {
    let clipped = Layer {
        clip: Some(LayerClip {
            x: 1.0,
            y: 2.0,
            width: 3.0,
            height: 4.0,
        }),
        ..layer(LayerKind::Preview, 0.0)
    };
    let layout = PreviewLayout::from_layers(&[clipped], 2.0);
    let Present::Canvas(_, _, Some(clip)) = layout.layers[0] else {
        panic!("expected a clipped canvas");
    };
    assert_eq!(
        (clip.x, clip.y, clip.width, clip.height),
        (2.0, 4.0, 6.0, 8.0)
    );
}

#[test]
fn layer_json_matches_webview_payload() {
    let json = r#"[{"kind":{"type":"fill","rgba":255},"x":0,"y":0,"width":1,"height":1},
                  {"kind":{"type":"preview"},"x":0,"y":0,"width":1,"height":1}]"#;
    let layers: Vec<Layer> = serde_json::from_str(json).unwrap();
    assert_eq!(layers[0].kind, LayerKind::Fill { rgba: 255 });
    assert_eq!(layers[1].kind, LayerKind::Preview);
}

#[test]
fn plan_composes_only_visible_canvases() {
    let setup = setup_with_color();
    let none = plan(
        &setup,
        &PreviewLayout::default(),
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    assert_eq!(none.canvases.len(), 0);
    let recording = plan(
        &setup,
        &PreviewLayout::default(),
        true,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    assert_eq!(recording.canvases.len(), 1);
    assert_eq!(
        (none.base, none.rate),
        ((1920, 1080), rollive_setup::FrameRate::new(30, 1))
    );
    let both = [
        layer(LayerKind::Program, 0.0),
        layer(LayerKind::Preview, 0.0),
    ];
    let full = plan(
        &setup,
        &PreviewLayout::from_layers(&both, 1.0),
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    let kinds: Vec<_> = full.canvases.iter().map(|(c, _)| *c).collect();
    assert_eq!(kinds, [Canvas::Program, Canvas::Preview]);
    assert_eq!(full.canvases[0].1.len(), 2);
}

#[test]
fn content_is_uploaded_once_per_change() {
    let mut setup = setup_with_color();
    let mut cache = ContentCache::default();
    let now = std::time::Instant::now();
    let first = cache.changes(&setup.scenes, now);
    assert_eq!(first.uploads.len(), 0);
    assert_eq!(
        first.colors,
        [(setup.scenes.sources[0].id, RED, (1920, 1080))]
    );
    assert_eq!(first.alive.len(), 2);
    assert_eq!(cache.changes(&setup.scenes, now).colors.len(), 0);
    let bg = setup.scenes.sources[0].id;
    let text = SourceKind::Text(rollive_scene::TextSettings {
        color1: RED,
        color2: RED,
        ..rollive_scene::TextSettings::manual("Hola")
    });
    setup.scenes.update_source(bg, text).unwrap();
    let image = SourceKind::Image(rollive_scene::ImageSettings::file("/missing.png"));
    let scene = setup.scenes.program;
    setup.scenes.add_source(scene, "img", image).unwrap();
    let changed = cache.changes(&setup.scenes, now);
    assert_eq!(changed.uploads.len(), 1);
    assert!(changed.uploads[0].1.width > 0);
    assert_eq!(cache.changes(&setup.scenes, now).uploads.len(), 0);
}

#[test]
fn every_capture_source_stays_open_across_scenes() {
    use rollive_capture::VideoTarget;
    use rollive_desktop::preview::capture_targets;

    let mut setup = setup_with_color();
    let scene = setup.scenes.program;
    let scenes = &mut setup.scenes;
    let screen = SourceKind::Display {
        display_id: "1".into(),
        show_cursor: true,
        hide_rollive: true,
    };
    let window = SourceKind::Window {
        window_id: "7".into(),
        show_cursor: true,
        show_hidden: false,
        show_empty_names: false,
    };
    scenes.add_source(scene, "screen", screen).unwrap();
    scenes.add_source(scene, "win", window).unwrap();
    let cam = SourceKind::Camera {
        device_id: "0".into(),
        format: rollive_scene::CameraFormat::default(),
        buffering: true,
    };
    scenes.add_source(scene, "cam2", cam).unwrap();
    let other = scenes.add_scene("B");
    scenes
        .add_source(
            other,
            "game",
            SourceKind::Game {
                window_id: "9".into(),
            },
        )
        .unwrap();
    let app = SourceKind::Application {
        display_id: String::new(),
        bundle_id: "com.apple.finder".into(),
        show_cursor: false,
        show_hidden: false,
    };
    scenes.add_source(other, "app", app).unwrap();
    let targets = capture_targets(scenes, rollive_setup::FrameRate::new(30, 1));
    let kinds: Vec<_> = targets.iter().map(|(_, t)| t.clone()).collect();
    let screen = |show_cursor, hide_rollive| rollive_capture::ScreenOptions {
        show_cursor,
        hide_rollive,
        frame_rate: (30, 1),
        hdr: false,
    };
    let camera = |id: &str| VideoTarget::Camera {
        id: id.into(),
        format: rollive_scene::CameraFormat::default(),
        buffering: true,
    };
    assert_eq!(
        kinds,
        [
            camera(""),
            VideoTarget::Display {
                id: "1".into(),
                options: screen(true, true),
            },
            VideoTarget::Window {
                id: "7".into(),
                options: screen(true, false),
            },
            camera("0"),
            VideoTarget::Window {
                id: "9".into(),
                options: screen(true, false),
            },
            VideoTarget::Application {
                display: String::new(),
                bundle_id: "com.apple.finder".into(),
                options: screen(false, false),
            },
        ]
    );
}

#[test]
fn render_meter_averages_the_last_second() {
    use std::time::{Duration, Instant};

    use rollive_desktop::preview::{PreviewHandle, RenderMeter};

    let mut meter = RenderMeter::default();
    assert_eq!(meter.stats(0, 0).fps, 0.0);
    let start = Instant::now();
    for i in 0..90 {
        let readback = (i % 2 == 0).then(|| Duration::from_millis(1));
        meter.frame(
            start + Duration::from_millis(i * 1000 / 60),
            Duration::from_millis(2 + i % 2 * 2),
            readback,
        );
    }
    let stats = meter.stats(3, 1);
    assert_eq!(stats.fps, 60.0);
    assert!((stats.render_ms - 3.0).abs() < 0.01);
    assert!((stats.readback_ms - 1.0).abs() < 0.01);
    meter.frame(
        start + Duration::from_secs(3),
        Duration::from_millis(12),
        None,
    );
    let stats = meter.stats(3, 1);
    assert_eq!(stats.fps, 1.0);
    assert!((stats.render_ms - 12.0).abs() < 0.01);
    assert_eq!(stats.readback_ms, 0.0);
    let handle = PreviewHandle::default();
    handle.set_render_stats(stats);
    handle.resize((10, 20));
    let cam = rollive_scene::SourceId::new();
    assert_eq!(handle.source_sizes().len(), 0);
    assert!(handle.set_source_sizes([(cam, (1920, 1440))]));
    assert!(!handle.set_source_sizes([(cam, (1920, 1440))]));
    let sizes = handle.source_sizes();
    assert_eq!(
        (sizes[0].source, sizes[0].width, sizes[0].height),
        (cam, 1920, 1440)
    );
    assert_eq!(handle.render_stats(), stats);
    assert_eq!(handle.snapshot().1, (10, 20));
}

#[test]
fn focus_layer_previews_one_source() {
    let setup = setup_with_color();
    let source = setup.scenes.sources[0].id;
    let json = format!(
        r#"[{{"kind":{{"type":"focus","source":"{}"}},"x":0,"y":0,"width":1,"height":1}}]"#,
        source.0
    );
    let layers: Vec<Layer> = serde_json::from_str(&json).unwrap();
    let layout = PreviewLayout::from_layers(&layers, 1.0);
    assert_eq!(layout.focus, Some(Focus::Source(source)));
    let frame = plan(
        &setup,
        &layout,
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    assert_eq!(frame.canvases[0].0, Canvas::Focus);
    assert_eq!(
        frame.canvases[0].1[0].transform.bounds,
        rollive_scene::Bounds::Fit
    );
}

#[test]
fn scene_layer_previews_a_whole_scene() {
    let setup = setup_with_color();
    let scene = setup.scenes.program;
    let json = format!(
        r#"[{{"kind":{{"type":"scene","scene":"{}"}},"x":0,"y":0,"width":1,"height":1}}]"#,
        scene.0
    );
    let layers: Vec<Layer> = serde_json::from_str(&json).unwrap();
    let layout = PreviewLayout::from_layers(&layers, 1.0);
    assert_eq!(layout.focus, Some(Focus::Scene(scene)));
    assert!(layout.shows(Canvas::Focus));
    let frame = plan(
        &setup,
        &layout,
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    assert_eq!(
        frame.canvases[0],
        (
            Canvas::Focus,
            compose(&setup.scenes, scene, (1920, 1080), &ItemFades::default()).draws
        )
    );
}

#[test]
fn stopped_captures_wait_for_a_restart_and_unplugged_ones_retry() {
    use std::time::{Duration, Instant};

    use rollive_capture::{CaptureFailure, VideoTarget};
    use rollive_desktop::preview::{CaptureHealth, PreviewHandle};

    let screen = VideoTarget::Display {
        id: String::new(),
        options: rollive_capture::ScreenOptions::default(),
    };
    let camera = VideoTarget::Camera {
        id: "cam".into(),
        format: rollive_scene::CameraFormat::default(),
        buffering: true,
    };
    let start = Instant::now();
    let mut health = CaptureHealth::default();
    assert!(health.may_open(&screen));
    health.report(
        screen.clone(),
        CaptureFailure::Stopped("gone".into()),
        start,
    );
    health.report(camera.clone(), CaptureFailure::Disconnected, start);
    assert!(health.is_stopped(&screen));
    assert!(!health.may_open(&screen) && !health.may_open(&camera));
    let later = start + Duration::from_secs(3);
    health.retain(|_| true, later);
    assert!(health.may_open(&camera));
    assert!(!health.may_open(&screen));
    health.restart(&screen);
    assert!(health.may_open(&screen));
    health.report(
        screen.clone(),
        CaptureFailure::Stopped("again".into()),
        later,
    );
    health.retain(|target| *target != screen, later);
    assert!(health.may_open(&screen));
    health.opening_failed(camera.clone(), later);
    assert!(!health.may_open(&camera));

    let handle = PreviewHandle::default();
    let source = rollive_scene::SourceId::new();
    handle.request_restart(source);
    assert_eq!(handle.take_restarts(), [source]);
    assert_eq!(handle.take_restarts(), []);
    assert!(handle.set_stopped(vec![source]));
    assert!(!handle.set_stopped(vec![source]));
    assert_eq!(handle.stopped(), [source]);
}

#[test]
fn captures_share_their_sound_with_the_audio_engine() {
    use rollive_capture::AudioBuffer;
    use rollive_desktop::preview::PreviewHandle;

    let handle = PreviewHandle::default();
    let source = rollive_scene::SourceId::new();
    assert!(handle.capture_audio(source).is_none());
    let buffer = AudioBuffer::new(2, 48_000, 1);
    buffer.push(&[0.5, 0.5]);
    assert!(handle.set_capture_audio(vec![(source, buffer.clone())]));
    assert!(!handle.set_capture_audio(vec![(source, buffer)]));
    assert_eq!(handle.capture_audio_sources(), [source]);
    let shared = handle.capture_audio(source).unwrap();
    assert_eq!(shared.drain().samples, [0.5, 0.5]);
}

#[test]
fn a_disabled_preview_is_left_out_of_the_main_window() {
    use rollive_desktop::preview::PreviewHandle;
    let handle = PreviewHandle::default();
    let layout = PreviewLayout::from_layers(
        &[
            layer(LayerKind::Preview, 0.0),
            layer(LayerKind::Program, 10.0),
        ],
        1.0,
    );
    handle.set_layout(layout.clone());
    assert!(handle.preview_enabled());
    assert_eq!(handle.snapshot().0, layout);
    handle.set_preview_enabled(false);
    assert!(!handle.preview_enabled());
    let shown = handle.snapshot().0;
    assert!(!shown.shows(Canvas::Preview) && shown.shows(Canvas::Program));
    assert_eq!(layout.without(Canvas::Preview), shown);
    handle.set_preview_enabled(true);
    assert!(handle.snapshot().0.shows(Canvas::Preview));
}

#[test]
fn presenting_prefers_mailbox_and_never_waits_for_vsync() {
    use wgpu::PresentMode::{AutoNoVsync, Fifo, Immediate, Mailbox};
    assert_eq!(present_mode(&[Fifo, Mailbox, Immediate]), Mailbox);
    assert_eq!(present_mode(&[Fifo, Immediate]), AutoNoVsync);
    assert_eq!(present_mode(&[Fifo]), AutoNoVsync);
}

#[test]
fn only_shown_or_drawn_sources_are_visible() {
    let mut setup = setup_with_color();
    let shown = setup.scenes.scene(setup.scenes.program).unwrap().items[0].source;
    let other = setup.scenes.add_scene("B");
    let hidden = setup
        .scenes
        .add_source(other, "hidden", SourceKind::color())
        .unwrap();
    let fades = ItemFades::default();
    let idle = plan(
        &setup,
        &PreviewLayout::default(),
        false,
        &SwitchSteps::default(),
        &fades,
    );
    let visible = VisibleSources::new(&setup.scenes, &idle);
    assert!(visible.contains(shown));
    assert!(!visible.contains(hidden));
    let cell = [layer(LayerKind::SceneCanvas { scene: other }, 0.0)];
    let multiview = plan(
        &setup,
        &PreviewLayout::from_layers(&cell, 1.0),
        false,
        &SwitchSteps::default(),
        &fades,
    );
    assert!(VisibleSources::new(&setup.scenes, &multiview).contains(hidden));
}

#[test]
fn a_source_shown_again_starts_from_its_device_newest_frame() {
    let (shown, hidden) = (
        rollive_scene::SourceId::new(),
        rollive_scene::SourceId::new(),
    );
    let both = [shown, hidden];
    let frame = |rgba| {
        Arc::new(rollive_media::VideoFrame::from(
            rollive_content::Frame::solid(rgba),
        ))
    };
    let newest = frame(RED);
    let mut handout = FrameHandout::default();
    let only_shown = |id| id == shown;
    let first = handout.hand_out(&both, Some(&newest), &only_shown);
    assert_eq!(first.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [shown]);
    let all = |_| true;
    let again = handout.hand_out(&both, None, &all);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].0, hidden);
    assert!(Arc::ptr_eq(&again[0].1, &newest));
    assert_eq!(handout.hand_out(&both, None, &all).len(), 0);
    let first = handout.hand_out(&both, Some(&newest), &only_shown);
    assert_eq!(first.len(), 1);
    handout.retain(|id| id == shown);
    assert_eq!(handout.hand_out(&both, None, &all).len(), 0);
}

#[test]
fn an_idle_preview_ticks_at_most_at_the_idle_rate() {
    let fast = FrameRate::new(60, 1);
    let slow = FrameRate::new(24, 1);
    assert_eq!(tick_rate(fast, true), IDLE_RATE);
    assert_eq!(tick_rate(fast, false), fast);
    assert_eq!(tick_rate(slow, true), slow);
}

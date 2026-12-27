use std::path::Path;
use std::thread;
use std::time::Duration;

use ffmpeg_next::codec::context::Context;
use ffmpeg_next::{format, frame, media};
use rollive_desktop::encoding::mix_settings;
use rollive_desktop::preview::{Layer, LayerKind, PreviewLayout, SwitchSteps, plan};
use rollive_desktop::projector::{MultiviewLook, projector_layout};
use rollive_desktop::recording::{RecordingHandle, recording_job};
use rollive_output::{EncoderPool, KeyedPicture};
use rollive_render::{Canvas, Compositor, Gpu, ItemFades, PlaneTarget, Readout};
use rollive_scene::{SceneKind, SourceId, SourceKind, Transform};
use rollive_setup::{
    OutputCanvas, ProjectorKind, RecordingContainer, Setup, SetupKind, VideoEncoderSettings,
    X264Preset, X264Settings,
};

#[path = "../../../crates/rollive-render/tests/support/device.rs"]
mod device;
use device::exclusive;

const MAIN: (u32, u32) = (640, 360);
const UPRIGHT: (u32, u32) = (1080, 1920);
const TICKS: u32 = 24;
const TICK_GAP: Duration = Duration::from_millis(15);
const SAMPLES_PER_TICK: usize = 3200;
/// Audio packets one file may lack, since each starts at its own encoder's first picture.
const KEYFRAME_LAG: usize = 4;
/// Luma of pure green in BT.709 limited range, and how far an encoded one may be from it.
const GREEN_LUMA: u8 = 173;
const LUMA_TOLERANCE: u8 = 12;

/// Main scenes "A", red, green and blue stripes with the green one in the middle, and "B", black.
fn setup() -> (Setup, SourceId, SourceId) {
    let mut setup = Setup::new("Live", SetupKind::Record, "A");
    (setup.video.base_width, setup.video.base_height) = MAIN;
    (setup.video.output_width, setup.video.output_height) = MAIN;
    setup.stream.encoder = VideoEncoderSettings::X264(X264Settings {
        preset: X264Preset::Ultrafast,
        keyint_s: 1,
        ..X264Settings::default()
    });
    setup.recording.container = RecordingContainer::HybridMp4;
    let scenes = &mut setup.scenes;
    let (a, b) = (scenes.program, scenes.add_scene("B"));
    let stripes = scenes.add_source(a, "stripes", color(0)).unwrap();
    let black = scenes.add_source(b, "black", color(0x0000_00ff)).unwrap();
    #[allow(clippy::cast_precision_loss, reason = "a small test canvas")]
    let whole = Transform::fill(MAIN.0 as f32, MAIN.1 as f32);
    for scene in [a, b] {
        let item = scenes.scene(scene).unwrap().items[0].id;
        scenes.set_transform(scene, item, whole).unwrap();
    }
    scenes.create_vertical(MAIN, &[]).unwrap();
    (setup, stripes, black)
}

fn color(rgba: u32) -> SourceKind {
    SourceKind::Color {
        rgba,
        width: MAIN.0,
        height: MAIN.1,
    }
}

fn stripes() -> Vec<u8> {
    (0..MAIN.0 * MAIN.1)
        .flat_map(|i| match i % MAIN.0 * 3 / MAIN.0 {
            0 => [255, 0, 0, 255],
            1 => [0, 255, 0, 255],
            _ => [0, 0, 255, 255],
        })
        .collect()
}

fn compositor(setup: &Setup, striped: SourceId, black: SourceId) -> Compositor {
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), MAIN);
    compositor.set_output_color(&setup.video.color);
    compositor.set_pixels(striped, MAIN, &stripes());
    compositor.set_color(black, 0x0000_00ff, MAIN);
    compositor
}

/// Composes the canvases as the render thread does.
fn compose(compositor: &mut Compositor, setup: &Setup, layout: &PreviewLayout, recording: bool) {
    let frame = plan(
        setup,
        layout,
        recording,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    compositor.resize(frame.base);
    for (canvas, size) in &frame.sizes {
        compositor.size_canvas(*canvas, *size);
    }
    for (canvas, draws) in &frame.canvases {
        compositor.render(*canvas, draws);
    }
}

/// Composes both canvases and hands them to the encoders, waiting for the GPU so that a slow one
/// does not fall ticks behind.
fn tick(compositor: &mut Compositor, setup: &Setup, pool: &EncoderPool) {
    compose(compositor, setup, &PreviewLayout::default(), true);
    let mut pictures = Vec::new();
    for key in pool.picture_keys() {
        let canvas = match key.canvas {
            OutputCanvas::Main => Canvas::Program,
            OutputCanvas::Vertical => Canvas::Vertical,
        };
        let settings = mix_settings(setup, key);
        compositor.set_plane_target(canvas, &settings, PlaneTarget::Readback);
        if let Some(Readout::Frame(picture)) = compositor.mix_output(canvas, &settings) {
            pictures.extend(KeyedPicture::new(key, picture));
        }
    }
    compositor.end_frame();
    compositor
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    pool.push_video(pictures);
    pool.push_audio(&[vec![0.1; SAMPLES_PER_TICK]]);
    thread::sleep(TICK_GAP);
}

struct Recorded {
    size: (u32, u32),
    /// Luma at the left edge, the centre and the right edge of the last picture.
    luma: [u8; 3],
    pictures: usize,
    audio_packets: usize,
}

fn read(path: &Path) -> Recorded {
    let mut input = format::input(path).unwrap();
    let video = input.streams().best(media::Type::Video).unwrap();
    let audio = input.streams().best(media::Type::Audio).unwrap().index();
    let index = video.index();
    let mut decoder = Context::from_parameters(video.parameters())
        .unwrap()
        .decoder()
        .video()
        .unwrap();
    let (mut shown, mut last) = (frame::Video::empty(), [0; 3]);
    let (mut pictures, mut audio_packets) = (0, 0);
    let mut drain = |decoder: &mut ffmpeg_next::decoder::Video| {
        while decoder.receive_frame(&mut shown).is_ok() {
            pictures += 1;
            let width = shown.width() as usize;
            let row = shown.height() as usize / 2 * shown.stride(0);
            last = [8, width / 2, width - 8].map(|x| shown.data(0)[row + x]);
        }
    };
    for (stream, packet) in input.packets() {
        if stream.index() == audio {
            audio_packets += 1;
        } else if stream.index() == index {
            decoder.send_packet(&packet).unwrap();
            drain(&mut decoder);
        }
    }
    decoder.send_eof().unwrap();
    drain(&mut decoder);
    Recorded {
        size: (decoder.width(), decoder.height()),
        luma: last,
        pictures,
        audio_packets,
    }
}

#[test]
fn both_canvases_record_their_own_scenes_with_the_same_audio() {
    let _device = exclusive();
    let dir = tempfile::tempdir().unwrap();
    let (mut setup, striped, black) = setup();
    let mut compositor = compositor(&setup, striped, black);
    let pool = EncoderPool::default();
    let recording = RecordingHandle::default();
    recording
        .start(&pool, recording_job(&setup, dir.path()))
        .unwrap();

    for _ in 0..TICKS {
        tick(&mut compositor, &setup, &pool);
    }
    let main_b = setup
        .scenes
        .scenes
        .iter()
        .find(|s| s.kind == SceneKind::Scene && s.name == "B")
        .unwrap()
        .id;
    setup.scenes.link_vertical(false).unwrap();
    setup.scenes.set_program(main_b).unwrap();
    for _ in 0..TICKS {
        tick(&mut compositor, &setup, &pool);
    }

    let (status, _) = recording.stop().unwrap();
    assert_eq!(status.files.len(), 2, "{:?}", status.files);
    assert!(status.files[1].ends_with("-vertical.mp4"));
    let [main, upright] = [0, 1].map(|i| read(Path::new(&status.files[i])));
    assert_eq!((main.size, upright.size), (MAIN, UPRIGHT));
    assert!(main.pictures > 0 && upright.pictures > 0);
    let lag = main.audio_packets.abs_diff(upright.audio_packets);
    assert!(main.audio_packets > 0 && lag <= KEYFRAME_LAG, "{lag}");
    assert!(main.luma.iter().all(|y| *y < 30), "{:?}", main.luma);
    assert!(
        upright
            .luma
            .iter()
            .all(|y| y.abs_diff(GREEN_LUMA) < LUMA_TOLERANCE),
        "only the green middle fills the vertical canvas: {:?}",
        upright.luma
    );
}

#[test]
fn both_programs_are_composed_when_the_window_shows_them() {
    let _device = exclusive();
    let (setup, ..) = setup();
    let layer = |kind| Layer {
        kind,
        x: 0.0,
        y: 0.0,
        width: 90.0,
        height: 160.0,
        clip: None,
    };
    let layout = PreviewLayout::from_layers(
        &[layer(LayerKind::Program), layer(LayerKind::Vertical)],
        2.0,
    );
    let frame = plan(
        &setup,
        &layout,
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    let shown: Vec<Canvas> = frame.canvases.iter().map(|(canvas, _)| *canvas).collect();
    assert_eq!(shown, [Canvas::Program, Canvas::Vertical]);
    assert_eq!(frame.sizes, [(Canvas::Vertical, UPRIGHT)]);
}

#[test]
fn a_vertical_scene_projector_shows_the_whole_upright_scene() {
    let _device = exclusive();
    let (setup, striped, black) = setup();
    let scene = setup.scenes.vertical.unwrap().program;
    let kind = ProjectorKind::Scene { scene };
    let layout = projector_layout(&setup, kind, MAIN, &MultiviewLook::default());
    let mut compositor = compositor(&setup, striped, black);
    compose(&mut compositor, &setup, &layout, false);
    let picture = compositor
        .read_canvas(Canvas::VerticalScene(scene))
        .unwrap();
    assert_eq!((picture.width, picture.height), UPRIGHT);
    let (width, height) = (UPRIGHT.0 as usize, UPRIGHT.1 as usize);
    for (x, y) in [(8, 8), (width / 2, height / 2), (width - 8, height - 8)] {
        let at = (y * width + x) * 4;
        assert_eq!(picture.rgba[at..at + 4], [0, 255, 0, 255], "at {x}, {y}");
    }
}

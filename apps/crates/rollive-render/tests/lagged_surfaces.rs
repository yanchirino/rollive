#![cfg(target_os = "macos")]

use rollive_media::{NativeSurface, Picture, PixelFormat};
use rollive_render::{Canvas, Compositor, Draw, Gpu, MixSettings, PlaneTarget, Readout, Rect};
use rollive_scene::SourceId;
use rollive_setup::{ColorFormat, ColorRange, ColorSettings, DownscaleFilter};

#[path = "support/device.rs"]
mod device;
use device::exclusive;

const SIZE: (u32, u32) = (64, 36);
const SOURCE: SourceId = SourceId(uuid::Uuid::nil());
const TEAL: u32 = 0x2080_a0ff;
/// The most buffers a surface pool lets consumers hold.
const POOL_LIMIT: usize = 16;
const MAX_TICKS: usize = 64;

fn stage(color: &ColorSettings) -> Compositor {
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
    compositor.set_output_color(color);
    compositor.set_color(SOURCE, TEAL, SIZE);
    #[allow(clippy::cast_precision_loss, reason = "a small test canvas")]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: SIZE.0 as f32,
        height: SIZE.1 as f32,
    };
    compositor.render(Canvas::Program, &[Draw::stretched(SOURCE, whole)]);
    compositor
}

fn settings(color: ColorSettings) -> MixSettings {
    MixSettings {
        output: SIZE,
        filter: DownscaleFilter::default(),
        color,
    }
}

/// One tick that waits for the GPU, so the frame drawn on it is ready on the next.
fn tick(compositor: &mut Compositor, settings: &MixSettings) -> Option<Readout> {
    let readout = compositor.mix_output(Canvas::Program, settings);
    compositor.end_frame();
    compositor
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    readout
}

/// The second frame of a mix drawn into `target`, the first one that can be ready.
fn second(color: ColorSettings, target: PlaneTarget) -> Readout {
    let mut compositor = stage(&color);
    let settings = settings(color);
    compositor.set_plane_target(Canvas::Program, &settings, target);
    assert!(tick(&mut compositor, &settings).is_none());
    tick(&mut compositor, &settings).expect("previous frame ready")
}

#[test]
fn surfaces_hold_the_planes_the_readback_would() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let read = second(color, PlaneTarget::Readback)
        .frame()
        .expect("read back")
        .planes()
        .planes
        .concat();
    let Readout::Surface(frame) = second(color, PlaneTarget::Surface) else {
        panic!("drawn into a surface");
    };
    assert_eq!(frame.size(), SIZE);
    assert!(frame.plane(0, SIZE.0 as usize).is_none());
    let Some(NativeSurface::IoSurface(buffer)) = frame.surface() else {
        panic!("an IOSurface");
    };
    assert_eq!(buffer.read(PixelFormat::Nv12).expect("readable"), read);
}

#[test]
fn ten_bit_planes_go_to_surfaces_too() {
    let _device = exclusive();
    let color = ColorSettings {
        format: ColorFormat::P010,
        ..ColorSettings::default()
    };
    assert!(matches!(
        second(color, PlaneTarget::Surface),
        Readout::Surface(_)
    ));
}

#[test]
fn layouts_without_a_surface_are_read_back() {
    let _device = exclusive();
    let full = ColorSettings {
        range: ColorRange::Full,
        ..ColorSettings::default()
    };
    let planar = ColorSettings {
        format: ColorFormat::I420,
        ..ColorSettings::default()
    };
    for color in [full, planar] {
        assert!(matches!(
            second(color, PlaneTarget::Surface),
            Readout::Frame(_)
        ));
    }
}

#[test]
fn held_surfaces_skip_frames_until_released() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = stage(&color);
    let settings = settings(color);
    compositor.set_plane_target(Canvas::Program, &settings, PlaneTarget::Surface);
    let mut held = Vec::new();
    let mut skipped = false;
    for _ in 0..MAX_TICKS {
        match tick(&mut compositor, &settings) {
            Some(Readout::Surface(frame)) => held.push(frame),
            Some(Readout::Skipped) => {
                skipped = true;
                break;
            }
            _ => {}
        }
    }
    assert!(skipped);
    assert!(held.len() <= POOL_LIMIT);
    drop(held);
    let next = (0..MAX_TICKS).find_map(|_| match tick(&mut compositor, &settings) {
        Some(Readout::Surface(frame)) => Some(frame),
        _ => None,
    });
    assert!(next.is_some());
}

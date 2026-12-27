use rollive_media::Frame;
use rollive_render::{Canvas, Compositor, Draw, Gpu, Rect};
use rollive_scene::SourceId;
use rollive_setup::{ColorFormat, ColorSettings, ColorSpace};

#[path = "support/device.rs"]
mod device;
use device::exclusive;

const BASE: (u32, u32) = (16, 8);
const FEED: (u32, u32) = (4, 2);
const SOURCE: SourceId = SourceId(uuid::Uuid::nil());

fn paint(compositor: &mut Compositor, rgba: [u8; 4]) {
    compositor.set_pixels(SOURCE, BASE, &rgba.repeat((BASE.0 * BASE.1) as usize));
    #[allow(clippy::cast_precision_loss)]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: BASE.0 as f32,
        height: BASE.1 as f32,
    };
    compositor.render(Canvas::Program, &[Draw::stretched(SOURCE, whole)]);
}

fn next(compositor: &mut Compositor) -> Option<Frame> {
    let frame = compositor.return_feed(Canvas::Program, FEED);
    compositor.end_frame();
    compositor
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    frame
}

fn near(frame: &Frame, rgba: [u8; 4]) -> bool {
    frame
        .rgba
        .chunks(4)
        .all(|pixel| pixel.iter().zip(rgba).all(|(a, b)| a.abs_diff(b) <= 1))
}

#[test]
fn the_feed_is_reduced_and_arrives_one_frame_later() {
    let _device = exclusive();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    paint(&mut compositor, [200, 90, 30, 255]);
    assert!(next(&mut compositor).is_none());
    paint(&mut compositor, [10, 20, 240, 255]);
    let first = next(&mut compositor).expect("previous frame mapped");
    assert_eq!((first.width, first.height), FEED);
    assert_eq!(first.rgba.len(), (FEED.0 * FEED.1 * 4) as usize);
    assert!(near(&first, [200, 90, 30, 255]), "{:?}", first.rgba);
    let second = next(&mut compositor).expect("previous frame mapped");
    assert!(near(&second, [10, 20, 240, 255]), "{:?}", second.rgba);
}

#[test]
fn a_frame_without_the_feed_starts_it_over() {
    let _device = exclusive();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    paint(&mut compositor, [90, 90, 90, 255]);
    next(&mut compositor);
    assert!(next(&mut compositor).is_some());
    compositor.end_frame();
    assert!(next(&mut compositor).is_none());
}

#[test]
fn a_wide_canvas_reaches_the_feed_as_displayed() {
    let _device = exclusive();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    compositor.set_output_color(&ColorSettings {
        format: ColorFormat::P010,
        space: ColorSpace::Bt2100Pq,
        ..ColorSettings::default()
    });
    paint(&mut compositor, [200, 90, 30, 255]);
    next(&mut compositor);
    let frame = next(&mut compositor).expect("previous frame mapped");
    assert!(near(&frame, [200, 90, 30, 255]), "{:?}", frame.rgba);
}

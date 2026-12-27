use rollive_media::{Frame, VideoPlanes};
use rollive_render::{Compositor, Gpu, Readout, rgba_to_planes};
use rollive_scene::SourceId;
use rollive_setup::{ColorFormat, ColorSettings, ColorSpace};

#[path = "support/device.rs"]
mod device;
use device::exclusive;

const BASE: (u32, u32) = (16, 16);
const PICTURE: (u32, u32) = (6, 4);
const SOURCE: SourceId = SourceId(uuid::Uuid::nil());

fn solid(rgba: [u8; 4]) -> Frame {
    Frame {
        width: PICTURE.0,
        height: PICTURE.1,
        rgba: rgba.repeat((PICTURE.0 * PICTURE.1) as usize),
    }
}

/// Uploads `rgba` as the source's new picture and converts it, ending the frame.
fn step(compositor: &mut Compositor, rgba: [u8; 4], color: &ColorSettings) -> Option<VideoPlanes> {
    compositor.set_pixels(SOURCE, PICTURE, &solid(rgba).rgba);
    let frame = compositor.mix_source(SOURCE, color);
    compositor.end_frame();
    compositor
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    frame.and_then(Readout::frame).map(|f| f.planes())
}

fn wide(plane: &[u8]) -> Vec<u16> {
    plane
        .chunks(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .collect()
}

#[test]
fn each_source_picture_is_converted_at_its_size_one_picture_later() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    let (orange, blue) = ([200, 90, 30, 255], [10, 20, 240, 255]);
    assert!(step(&mut compositor, orange, &color).is_none());
    let first = step(&mut compositor, blue, &color).expect("previous picture mapped");
    assert_eq!((first.width, first.height), PICTURE);
    assert_eq!(first.planes, rgba_to_planes(&solid(orange), &color).planes);
    compositor.end_frame();
    let second = step(&mut compositor, orange, &color).expect("frames without pictures wait");
    assert_eq!(second.planes, rgba_to_planes(&solid(blue), &color).planes);
}

#[test]
fn sdr_and_hdr_conversions_match_the_cpu_reference() {
    let _device = exclusive();
    let tint = [200, 90, 30, 255];
    for (format, space) in [
        (ColorFormat::I420, ColorSpace::Bt709),
        (ColorFormat::P010, ColorSpace::Bt709),
        (ColorFormat::I010, ColorSpace::Bt2100Pq),
    ] {
        let color = ColorSettings {
            format,
            space,
            ..ColorSettings::default()
        };
        let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
        step(&mut compositor, tint, &color);
        let gpu = step(&mut compositor, tint, &color).expect("previous picture mapped");
        let cpu = rgba_to_planes(&solid(tint), &color);
        let tolerance = 1 << (format.bit_depth() - 7);
        for (g, c) in gpu.planes.iter().zip(&cpu.planes) {
            let near = if format.is_high_precision() {
                wide(g)
                    .iter()
                    .zip(wide(c))
                    .all(|(a, b)| a.abs_diff(b) <= tolerance)
            } else {
                g.iter().zip(c).all(|(a, b)| a.abs_diff(*b) <= 1)
            };
            assert!(near, "{format:?} {space:?}: {g:?} vs {c:?}");
        }
    }
}

#[test]
fn clearing_or_dropping_the_source_starts_its_conversion_over() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let gray = [90, 90, 90, 255];
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    step(&mut compositor, gray, &color);
    compositor.clear_source_mixes();
    assert!(step(&mut compositor, gray, &color).is_none());
    compositor.retain_sources(&[]);
    assert!(compositor.mix_source(SOURCE, &color).is_none());
    assert!(step(&mut compositor, gray, &color).is_none());
}

#[test]
fn bgra_sources_convert_like_their_rgba_picture() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    let bgra = rollive_media::VideoFrame {
        width: PICTURE.0,
        height: PICTURE.1,
        format: rollive_media::PixelFormat::Bgra8,
        pixels: rollive_media::FramePixels::Memory(
            [30, 90, 200, 255].repeat((PICTURE.0 * PICTURE.1) as usize),
        ),
    };
    let mut planes = None;
    for _ in 0..2 {
        compositor.set_frame(SOURCE, &bgra);
        planes = compositor.mix_source(SOURCE, &color);
        compositor.end_frame();
        compositor
            .gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
    }
    let planes = planes
        .and_then(Readout::frame)
        .expect("previous picture mapped")
        .planes();
    let reference = rgba_to_planes(&solid([200, 90, 30, 255]), &color).planes;
    assert_eq!(planes.planes, reference);
}

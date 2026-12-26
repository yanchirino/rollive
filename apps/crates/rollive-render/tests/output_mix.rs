use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rollive_media::{Frame, VideoPlanes};
use rollive_media::{Picture, PlaneRows};
use rollive_render::{
    Canvas, Compositor, Draw, Gpu, Kernel, MixSettings, Readout, Rect, rgba_to_planes,
};
use rollive_scene::{FilterKind, FilterType, SdrGamma, SourceId, ToneTransform};
use rollive_setup::{ColorFormat, ColorRange, ColorSettings, ColorSpace, DownscaleFilter};

const BASE: (u32, u32) = (8, 8);
const SOURCE: SourceId = SourceId(uuid::Uuid::nil());
/// The tests share one device, and a poll on another test's thread can claim this test's
/// mapping and run its callback only after this thread's own wait has returned.
static DEVICE: Mutex<()> = Mutex::new(());

fn exclusive() -> MutexGuard<'static, ()> {
    DEVICE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn solid(rgba: [u8; 4], size: (u32, u32)) -> Frame {
    Frame {
        width: size.0,
        height: size.1,
        rgba: rgba.repeat((size.0 * size.1) as usize),
    }
}

fn stage(rgba: [u8; 4], color: &ColorSettings, filters: &[FilterKind]) -> Compositor {
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), BASE);
    compositor.set_output_color(color);
    compositor.set_pixels(SOURCE, BASE, &solid(rgba, BASE).rgba);
    let kinds: Vec<&FilterKind> = filters.iter().collect();
    compositor.apply_filters(SOURCE, &kinds, Duration::ZERO);
    #[allow(clippy::cast_precision_loss)]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: BASE.0 as f32,
        height: BASE.1 as f32,
    };
    compositor.render(Canvas::Program, &[Draw::stretched(SOURCE, whole)]);
    compositor
}

fn wait(compositor: &Compositor) {
    compositor
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
}

/// Converts the program canvas, ending the frame and waiting for the copy to deliver it.
fn mixed(compositor: &mut Compositor, settings: &MixSettings) -> VideoPlanes {
    let first = compositor.mix_output(Canvas::Program, settings);
    assert!(first.is_none(), "a new mix starts one frame behind");
    compositor.end_frame();
    wait(compositor);
    let frame = compositor.mix_output(Canvas::Program, settings);
    compositor.end_frame();
    frame
        .and_then(Readout::frame)
        .expect("previous frame mapped")
        .planes()
}

fn close(a: &[u8], b: &[u8], tolerance: i32) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| (i32::from(*x) - i32::from(*y)).abs() <= tolerance)
}

#[test]
fn the_low_resolution_kernel_takes_over_below_half_size() {
    let base = (2560, 1440);
    assert_eq!(
        Kernel::for_output(base, (1920, 1080), DownscaleFilter::Bicubic),
        Kernel::Bicubic
    );
    assert_eq!(
        Kernel::for_output((3840, 2160), (1280, 720), DownscaleFilter::Lanczos),
        Kernel::LowRes
    );
    assert_eq!(
        Kernel::for_output((3840, 2160), (1280, 2160), DownscaleFilter::Area),
        Kernel::Area
    );
    assert_eq!(
        Kernel::for_output(base, base, DownscaleFilter::Bilinear),
        Kernel::Bilinear
    );
    assert_eq!(
        Kernel::for_output((1280, 720), (1920, 1080), DownscaleFilter::Lanczos),
        Kernel::Lanczos
    );
}

/// The first sample of each plane of `rgb` converted for `color`.
fn samples(rgb: [u8; 3], color: &ColorSettings) -> Vec<u32> {
    let frame = solid([rgb[0], rgb[1], rgb[2], 255], (1, 1));
    rgba_to_planes(&frame, color)
        .planes
        .iter()
        .map(|plane| match plane.len() {
            1 => u32::from(plane[0]),
            _ => u32::from(u16::from_le_bytes([plane[0], plane[1]])),
        })
        .collect()
}

#[test]
fn matrices_follow_the_standard_levels() {
    let limited = ColorSettings {
        format: ColorFormat::I444,
        ..ColorSettings::default()
    };
    assert_eq!(samples([255; 3], &limited), [235, 128, 128]);
    assert_eq!(samples([0; 3], &limited)[0], 16);
    assert_eq!(samples([255, 0, 0], &limited)[2], 240);
    let full = ColorSettings {
        range: ColorRange::Full,
        ..limited
    };
    assert_eq!(samples([255; 3], &full)[0], 255);
    let bt601 = ColorSettings {
        space: ColorSpace::Bt601,
        ..limited
    };
    assert_eq!(samples([255, 0, 0], &bt601)[0], 81);
    let ten = ColorSettings {
        format: ColorFormat::I010,
        ..limited
    };
    assert_eq!(samples([255; 3], &ten)[0], 940);
    assert_eq!(samples([0; 3], &ten)[1], 512);
}

#[test]
fn transfers_match_the_reference_curves() {
    let hdr = |space, sdr_white_nits, hdr_peak_nits| {
        let color = ColorSettings {
            format: ColorFormat::I010,
            space,
            sdr_white_nits,
            hdr_peak_nits,
            ..ColorSettings::default()
        };
        samples([255; 3], &color)[0]
    };
    let pq = hdr(ColorSpace::Bt2100Pq, 100, 1000);
    assert!((507..=511).contains(&pq), "{pq}");
    assert_eq!(hdr(ColorSpace::Bt2100Pq, 10_000, 1000), 940);
    let hlg = hdr(ColorSpace::Bt2100Hlg, 1000, 1000);
    assert!((931..=940).contains(&hlg), "{hlg}");
    assert!(hdr(ColorSpace::Bt2100Hlg, 1000, 4000) < hlg);
}

#[test]
fn cpu_conversion_writes_every_format() {
    let gray = solid([128, 128, 128, 255], (4, 2));
    let nv12 = rgba_to_planes(&gray, &ColorSettings::default());
    assert_eq!(nv12.planes[0], [126; 8]);
    assert_eq!(nv12.planes[1], [128; 4]);
    let full = ColorSettings {
        range: ColorRange::Full,
        format: ColorFormat::I420,
        ..ColorSettings::default()
    };
    let i420 = rgba_to_planes(&gray, &full);
    assert_eq!(i420.planes.len(), 3);
    assert_eq!(i420.planes[0], [128; 8]);
    let p010 = ColorSettings {
        format: ColorFormat::P010,
        ..ColorSettings::default()
    };
    let deep = rgba_to_planes(&gray, &p010);
    let first = u16::from_le_bytes([deep.planes[0][0], deep.planes[0][1]]);
    assert_eq!(first >> 6, 504);
    let rgb = ColorSettings {
        format: ColorFormat::Rgb,
        ..ColorSettings::default()
    };
    let bgra = rgba_to_planes(&solid([10, 20, 30, 255], (1, 1)), &rgb);
    assert_eq!(bgra.planes, [vec![30, 20, 10, 255]]);
    let pq = ColorSettings {
        format: ColorFormat::I010,
        space: ColorSpace::Bt2100Pq,
        ..ColorSettings::default()
    };
    let hdr = rgba_to_planes(&solid([255, 255, 255, 255], (2, 2)), &pq);
    let luma = u16::from_le_bytes([hdr.planes[0][0], hdr.planes[0][1]]);
    assert!((600..=615).contains(&luma), "{luma}");
}

#[test]
fn the_gpu_mix_matches_the_cpu_reference() {
    let _device = exclusive();
    let tint = [200, 90, 30, 255];
    for format in [
        ColorFormat::Nv12,
        ColorFormat::I420,
        ColorFormat::I444,
        ColorFormat::Rgb,
    ] {
        for range in [ColorRange::Partial, ColorRange::Full] {
            let color = ColorSettings {
                format,
                range,
                ..ColorSettings::default()
            };
            let mut compositor = stage(tint, &color, &[]);
            assert_eq!(
                compositor.canvas_format(),
                wgpu::TextureFormat::Rgba8UnormSrgb
            );
            let settings = MixSettings {
                output: (4, 4),
                filter: DownscaleFilter::Bicubic,
                color,
            };
            let gpu = mixed(&mut compositor, &settings);
            let cpu = rgba_to_planes(&solid(tint, (4, 4)), &color);
            assert_eq!((gpu.width, gpu.height), (4, 4));
            for (g, c) in gpu.planes.iter().zip(&cpu.planes) {
                assert!(close(g, c, 1), "{format:?} {range:?}: {g:?} vs {c:?}");
            }
        }
    }
}

#[test]
fn an_output_at_canvas_size_matches_the_cpu_reference() {
    let _device = exclusive();
    let tint = [200, 90, 30, 255];
    for format in [ColorFormat::Nv12, ColorFormat::I444, ColorFormat::Rgb] {
        let color = ColorSettings {
            format,
            ..ColorSettings::default()
        };
        let mut compositor = stage(tint, &color, &[]);
        let settings = MixSettings {
            output: BASE,
            filter: DownscaleFilter::Lanczos,
            color,
        };
        let gpu = mixed(&mut compositor, &settings);
        let cpu = rgba_to_planes(&solid(tint, BASE), &color);
        assert_eq!((gpu.width, gpu.height), BASE);
        for (g, c) in gpu.planes.iter().zip(&cpu.planes) {
            assert!(close(g, c, 1), "{format:?}: {g:?} vs {c:?}");
        }
    }
    let hdr = ColorSettings {
        format: ColorFormat::P010,
        ..ColorSettings::default()
    };
    let mut wide = stage(tint, &hdr, &[]);
    let settings = MixSettings {
        output: BASE,
        filter: DownscaleFilter::Bicubic,
        color: hdr,
    };
    let gpu = mixed(&mut wide, &settings);
    let cpu = rgba_to_planes(&solid(tint, BASE), &hdr);
    let luma = |plane: &[u8]| u16::from_le_bytes([plane[0], plane[1]]) >> 6;
    assert!(luma(&gpu.planes[0]).abs_diff(luma(&cpu.planes[0])) <= 1);
}

#[test]
fn each_frame_arrives_one_tick_later_with_its_render_time() {
    let _device = exclusive();
    let settings = MixSettings {
        output: (4, 4),
        filter: DownscaleFilter::Bilinear,
        color: ColorSettings {
            format: ColorFormat::Rgb,
            ..ColorSettings::default()
        },
    };
    let mut compositor = stage([255, 0, 0, 255], &settings.color, &[]);
    let before = std::time::Instant::now();
    assert!(compositor.mix_output(Canvas::Program, &settings).is_none());
    compositor.end_frame();
    wait(&compositor);
    compositor.set_pixels(SOURCE, BASE, &solid([0, 0, 255, 255], BASE).rgba);
    #[allow(clippy::cast_precision_loss)]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: BASE.0 as f32,
        height: BASE.1 as f32,
    };
    compositor.render(Canvas::Program, &[Draw::stretched(SOURCE, whole)]);
    let red = compositor
        .mix_output(Canvas::Program, &settings)
        .and_then(Readout::frame)
        .unwrap();
    assert!(red.rendered() >= before && red.rendered() <= std::time::Instant::now());
    assert_eq!(red.planes().planes[0][..4], [0, 0, 255, 255]);
    drop(red);
    compositor.end_frame();
    wait(&compositor);
    let blue = compositor
        .mix_output(Canvas::Program, &settings)
        .and_then(Readout::frame)
        .unwrap();
    assert_eq!(blue.planes().planes[0][..4], [255, 0, 0, 255]);
}

#[test]
fn new_settings_or_a_skipped_tick_start_the_ring_over() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = stage([90, 90, 90, 255], &color, &[]);
    let small = MixSettings {
        output: (4, 4),
        filter: DownscaleFilter::Bilinear,
        color,
    };
    mixed(&mut compositor, &small);
    wait(&compositor);
    let large = MixSettings {
        output: (6, 6),
        ..small
    };
    assert!(compositor.mix_output(Canvas::Program, &large).is_none());
    compositor.end_frame();
    compositor.end_frame();
    wait(&compositor);
    assert!(compositor.mix_output(Canvas::Program, &large).is_none());
}

#[test]
fn held_frames_grow_the_ring_then_skip_until_dropped() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = stage([90, 90, 90, 255], &color, &[]);
    let settings = MixSettings {
        output: (4, 4),
        filter: DownscaleFilter::Bilinear,
        color,
    };
    let tick = |compositor: &mut Compositor| {
        let readout = compositor.mix_output(Canvas::Program, &settings);
        compositor.end_frame();
        wait(compositor);
        readout
    };
    let held: Vec<_> = (0..9)
        .filter_map(|_| tick(&mut compositor).and_then(Readout::frame))
        .collect();
    assert_eq!(held.len(), 8);
    assert!(matches!(tick(&mut compositor), Some(Readout::Skipped)));
    drop(held);
    assert!(matches!(tick(&mut compositor), Some(Readout::Skipped)));
    assert!(matches!(tick(&mut compositor), Some(Readout::Frame(_))));
}

#[test]
fn mapped_frames_expose_their_planes_in_place() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = stage([90, 90, 90, 255], &color, &[]);
    let settings = MixSettings {
        output: (4, 4),
        filter: DownscaleFilter::Bilinear,
        color,
    };
    assert!(compositor.mix_output(Canvas::Program, &settings).is_none());
    compositor.end_frame();
    wait(&compositor);
    let frame = compositor
        .mix_output(Canvas::Program, &settings)
        .and_then(Readout::frame)
        .expect("previous frame mapped");
    let tight = frame.planes();
    assert_eq!(frame.size(), (4, 4));
    let shapes = color.format.planes(4, 4);
    for (index, shape) in shapes.iter().enumerate() {
        let row = shape.row_bytes();
        let PlaneRows { data, stride } = frame.plane(index, row).expect("plane mapped");
        assert!(stride >= row && stride.is_multiple_of(256));
        let rows: Vec<u8> = data
            .chunks(stride)
            .take(shape.height as usize)
            .flat_map(|line| line[..row].to_vec())
            .collect();
        assert_eq!(rows, tight.planes[index]);
    }
    assert!(frame.plane(shapes.len(), 0).is_none());
}

#[test]
fn wide_canvases_feed_deep_and_hdr_formats() {
    let _device = exclusive();
    let tint = [200, 90, 30, 255];
    for (format, space) in [
        (ColorFormat::P010, ColorSpace::Bt709),
        (ColorFormat::P216, ColorSpace::Bt709),
        (ColorFormat::I010, ColorSpace::Bt2100Pq),
        (ColorFormat::P416, ColorSpace::Bt2100Hlg),
    ] {
        let color = ColorSettings {
            format,
            space,
            ..ColorSettings::default()
        };
        let mut compositor = stage(tint, &color, &[]);
        assert_eq!(compositor.canvas_format(), wgpu::TextureFormat::Rgba16Float);
        let settings = MixSettings {
            output: (2, 2),
            filter: DownscaleFilter::Area,
            color,
        };
        let gpu = mixed(&mut compositor, &settings);
        let cpu = rgba_to_planes(&solid(tint, (2, 2)), &color);
        let wide = |plane: &[u8]| -> Vec<i32> {
            plane
                .chunks(2)
                .map(|p| i32::from(u16::from_le_bytes([p[0], p[1]])))
                .collect()
        };
        // P010 keeps its 10 bits at the top of each 16-bit sample.
        let stored_bits = if format == ColorFormat::P010 {
            16
        } else {
            format.bit_depth()
        };
        let tolerance = 1 << (stored_bits - 7);
        for (g, c) in gpu.planes.iter().zip(&cpu.planes) {
            let (g, c) = (wide(g), wide(c));
            let near = g.iter().zip(&c).all(|(a, b)| (a - b).abs() <= tolerance);
            assert!(near, "{format:?} {space:?}: {g:?} vs {c:?}");
        }
        let shown = compositor.read_canvas(Canvas::Program).unwrap();
        assert!(close(&shown.rgba[..4], &tint, 1), "{:?}", &shown.rgba[..4]);
    }
    let mut compositor = stage(tint, &ColorSettings::default(), &[]);
    compositor.set_output_color(&ColorSettings::default());
    assert_eq!(
        compositor.read_canvas(Canvas::Program).unwrap().rgba[..4],
        tint
    );
}

#[test]
fn hdr_filters_run_only_on_the_wide_canvas() {
    let _device = exclusive();
    let white = [255, 255, 255, 255];
    let tonemap = FilterKind::neutral(FilterType::HdrTonemap);
    let mut narrow = stage(
        white,
        &ColorSettings::default(),
        std::slice::from_ref(&tonemap),
    );
    assert_eq!(
        narrow.read_canvas(Canvas::Program).unwrap().rgba[..4],
        white
    );
    let hdr = ColorSettings {
        format: ColorFormat::P010,
        space: ColorSpace::Bt2100Pq,
        ..ColorSettings::default()
    };
    let read = |filters: &[FilterKind]| {
        stage(white, &hdr, filters)
            .read_canvas(Canvas::Program)
            .unwrap()
            .rgba[0]
    };
    let reinhard = read(&[tonemap]);
    assert!((189..=193).contains(&reinhard), "{reinhard}");
    let max_rgb = FilterKind::HdrTonemap {
        transform: ToneTransform::HdrMaxRgb,
        sdr_white_level_nits: 300,
        hdr_input_maximum_nits: 4000,
        hdr_output_maximum_nits: 1000,
        sdr_input_maximum_nits: 1000,
        sdr_output_maximum_nits: 300,
    };
    assert_eq!(read(&[max_rgb]), 255);
    let sdr_max = FilterKind::HdrTonemap {
        transform: ToneTransform::SdrMaxRgb,
        sdr_white_level_nits: 300,
        hdr_input_maximum_nits: 4000,
        hdr_output_maximum_nits: 1000,
        sdr_input_maximum_nits: 1000,
        sdr_output_maximum_nits: 300,
    };
    let rolled_off = read(&[sdr_max]);
    assert!((233..=239).contains(&rolled_off), "{rolled_off}");
    let dimmer = FilterKind::SdrOnHdr {
        gamma: SdrGamma::Srgb,
        sdr_white_level_nits: 150,
        power: 2.2,
    };
    let half = read(&[dimmer]);
    assert!((186..=190).contains(&half), "{half}");
    let power = FilterKind::SdrOnHdr {
        gamma: SdrGamma::Power,
        sdr_white_level_nits: 300,
        power: 2.2,
    };
    assert_eq!(read(&[power]), 255);
}

#[test]
fn each_output_size_gets_its_own_mix_in_the_same_tick() {
    let _device = exclusive();
    let color = ColorSettings::default();
    let mut compositor = stage([90, 90, 90, 255], &color, &[]);
    let small = MixSettings {
        output: (4, 4),
        filter: DownscaleFilter::Bilinear,
        color,
    };
    let large = MixSettings {
        output: (6, 6),
        ..small
    };
    let tick = |compositor: &mut Compositor| {
        let readouts = [small, large].map(|settings| {
            compositor
                .mix_output(Canvas::Program, &settings)
                .and_then(Readout::frame)
                .map(|frame| frame.size())
        });
        compositor.end_frame();
        wait(compositor);
        readouts
    };
    assert_eq!(tick(&mut compositor), [None, None]);
    for _ in 0..3 {
        assert_eq!(tick(&mut compositor), [Some((4, 4)), Some((6, 6))]);
    }
    compositor.retain_output_mixes(&[(Canvas::Program, large)]);
    assert_eq!(tick(&mut compositor), [None, Some((6, 6))]);
}

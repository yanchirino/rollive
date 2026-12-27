#![cfg(target_os = "macos")]

mod support;

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ffmpeg_next::codec::context::Context;
use ffmpeg_next::frame;
use rollive_media::Picture;
use rollive_output::{EncodedPacket, EncoderPool, VideoEncoder};
use rollive_render::{Canvas, Compositor, Draw, Gpu, MixSettings, PlaneTarget, Readout, Rect};
use rollive_scene::SourceId;
use rollive_setup::{
    ColorFormat, ColorSettings, DownscaleFilter, HardwareCodec, OutputCanvas, ProResSettings,
    VideoEncoderSettings, VideoToolboxSettings,
};
use support::{key, request, subscribe, video, x264};

const SIZE: (u32, u32) = (320, 180);
const GRAY: u32 = 0x8080_80ff;
const SOURCE: SourceId = SourceId(uuid::Uuid::nil());
const FRAMES: usize = 6;
const MAX_TICKS: usize = 500;
const TICK_GAP: Duration = Duration::from_millis(2);
const TOLERANCE: i16 = 4;
const BLACK_LUMA: u8 = 16;

fn videotoolbox() -> VideoEncoderSettings {
    VideoEncoderSettings::VideoToolbox(VideoToolboxSettings::for_codec(HardwareCodec::H264))
}

/// The first `count` frames a gray program converted into `target` comes out as.
fn converted(target: PlaneTarget, count: usize) -> Vec<Readout> {
    converted_as(ColorSettings::default(), target, count)
}

fn converted_as(color: ColorSettings, target: PlaneTarget, count: usize) -> Vec<Readout> {
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
    compositor.set_output_color(&color);
    compositor.set_color(SOURCE, GRAY, SIZE);
    let settings = MixSettings {
        output: SIZE,
        filter: DownscaleFilter::default(),
        color,
    };
    compositor.set_plane_target(Canvas::Program, &settings, target);
    #[allow(clippy::cast_precision_loss, reason = "a small test canvas")]
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: SIZE.0 as f32,
        height: SIZE.1 as f32,
    };
    let mut frames = Vec::new();
    for _ in 0..MAX_TICKS {
        compositor.render(Canvas::Program, &[Draw::stretched(SOURCE, whole)]);
        frames.extend(compositor.mix_output(Canvas::Program, &settings));
        compositor.end_frame();
        if frames.len() == count {
            break;
        }
        thread::sleep(TICK_GAP);
    }
    assert_eq!(frames.len(), count, "frames came out in time");
    frames
}

fn pictures(readouts: Vec<Readout>) -> Vec<Arc<dyn Picture>> {
    readouts
        .into_iter()
        .map(|readout| -> Arc<dyn Picture> {
            match readout {
                Readout::Frame(frame) => Arc::new(frame),
                Readout::Surface(frame) => Arc::new(frame),
                Readout::Skipped => panic!("no frame skipped"),
            }
        })
        .collect()
}

fn encoded(encoder: &mut VideoEncoder, pictures: &[Arc<dyn Picture>]) -> Vec<EncodedPacket> {
    let mut packets = Vec::new();
    for (pts, picture) in (0..).zip(pictures) {
        packets.extend(encoder.encode(picture, pts).expect("encodes"));
    }
    packets.extend(encoder.flush().expect("flushes"));
    packets
}

/// The luma rows of the first picture decoded from `packets`.
fn first_luma(encoder: &VideoEncoder, packets: &[EncodedPacket]) -> Vec<u8> {
    let mut decoder = Context::from_parameters(encoder.spec().parameters)
        .unwrap()
        .decoder()
        .video()
        .unwrap();
    let mut shown = frame::Video::empty();
    for packet in packets {
        decoder.send_packet(&packet.packet).unwrap();
        if decoder.receive_frame(&mut shown).is_ok() {
            break;
        }
    }
    let stride = shown.stride(0);
    shown
        .data(0)
        .chunks(stride)
        .take(SIZE.1 as usize)
        .flat_map(|line| line[..SIZE.0 as usize].to_vec())
        .collect()
}

/// The luma the read-back conversion of the same program carries.
fn expected_luma() -> u8 {
    let readout = converted(PlaneTarget::Readback, 1).remove(0);
    let luma = readout.frame().expect("read back").planes().planes[0][0];
    assert!(luma > BLACK_LUMA, "the program shows the gray source");
    luma
}

fn flat(luma: &[u8], expected: u8) -> bool {
    luma.len() == (SIZE.0 * SIZE.1) as usize
        && luma
            .iter()
            .all(|&y| (i16::from(y) - i16::from(expected)).abs() <= TOLERANCE)
}

#[test]
fn videotoolbox_encodes_surfaces_without_reading_their_planes() {
    let surfaces = pictures(converted(PlaneTarget::Surface, FRAMES));
    for picture in &surfaces {
        assert!(picture.surface().is_some());
        assert!(picture.plane(0, SIZE.0 as usize).is_none());
    }
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, videotoolbox())).unwrap();
    assert!(encoder.reads_surfaces());
    assert!(!encoder.fallback());
    let packets = encoded(&mut encoder, &surfaces);
    assert!(flat(&first_luma(&encoder, &packets), expected_luma()));
    drop(encoder);
    assert!(
        surfaces
            .iter()
            .all(|picture| Arc::strong_count(picture) == 1)
    );
}

#[test]
fn videotoolbox_on_surfaces_still_takes_read_back_pictures() {
    let mapped = pictures(converted(PlaneTarget::Readback, FRAMES));
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, videotoolbox())).unwrap();
    assert!(encoder.reads_surfaces());
    let packets = encoded(&mut encoder, &mapped);
    assert!(flat(&first_luma(&encoder, &packets), expected_luma()));
}

#[test]
fn encoders_that_read_planes_skip_surfaces() {
    let surfaces = pictures(converted(PlaneTarget::Surface, FRAMES));
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, x264(1000))).unwrap();
    assert!(!encoder.reads_surfaces());
    assert!(encoded(&mut encoder, &surfaces).is_empty());
}

#[test]
fn surfaces_go_to_a_picture_only_when_every_encoder_reads_them() {
    let pool = EncoderPool::default();
    let picture = key(SIZE);
    assert!(!pool.reads_surfaces(picture));
    let vt = request(Some(video(SIZE.0, SIZE.1, videotoolbox())), Vec::new());
    let (hardware, _hardware_inbox) = subscribe(&pool, &vt);
    assert!(pool.reads_surfaces(picture));
    let software = request(Some(video(SIZE.0, SIZE.1, x264(1000))), Vec::new());
    let (plain, _plain_inbox) = subscribe(&pool, &software);
    assert!(!pool.reads_surfaces(picture));
    drop(plain);
    assert!(pool.reads_surfaces(picture));
    drop(hardware);
    assert!(!pool.reads_surfaces(picture));
}

#[test]
fn every_videotoolbox_encoder_reads_ten_bit_surfaces() {
    let color = ColorSettings {
        format: ColorFormat::P010,
        ..ColorSettings::default()
    };
    let surfaces = pictures(converted_as(color, PlaneTarget::Surface, FRAMES));
    let encoders = [
        VideoEncoderSettings::VideoToolbox(VideoToolboxSettings::for_codec(HardwareCodec::Hevc)),
        VideoEncoderSettings::ProRes(ProResSettings::default()),
    ];
    for settings in encoders {
        // Virtual machines have no media engine for the hardware encoders.
        let Ok(mut encoder) = VideoEncoder::open(&rollive_output::EncoderSettings {
            canvas: OutputCanvas::Main,
            color,
            ..video(SIZE.0, SIZE.1, settings)
        }) else {
            continue;
        };
        assert!(encoder.reads_surfaces());
        assert!(!encoded(&mut encoder, &surfaces).is_empty());
    }
}

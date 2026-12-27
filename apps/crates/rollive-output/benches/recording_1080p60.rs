//! The recording pipeline frame by frame: GPU compositing and conversion to the encoder's planes,
//! encoding them straight from the mapped readback, and writing the hybrid MP4 the recorder uses.
//! Scenarios cover 1080p60 and 4K60, x264, two qualities, a capture uploaded while hidden, a
//! source recorded on its own and outputs at different sizes. Each group reports frames per
//! second; at 60 fps every stage has 16.7 ms per frame.

use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, Throughput, criterion_group, criterion_main};
use rollive_media::Picture;
use rollive_output::{
    EncoderSettings, Recorder, RecordingPlan, SplitPolicy, Track, TrackPacket, VideoEncoder,
};
use rollive_render::{Canvas, Compositor, Draw, Gpu, MixSettings, Readout, Rect};
use rollive_scene::SourceId;
use rollive_setup::{
    ColorSettings, DownscaleFilter, EncoderId, FrameRate, RecordingContainer, VideoEncoderSettings,
};

const FULL_HD: (u32, u32) = (1920, 1080);
const UHD: (u32, u32) = (3840, 2160);
const FPS: u32 = 60;
/// A camera-sized picture uploaded every frame, as a live source would.
const CAMERA: (u32, u32) = (1280, 720);
const CAMERA_TOP: f32 = 180.0;
const BACKGROUND: SourceId = SourceId(uuid::Uuid::from_u128(1));
const LIVE: SourceId = SourceId(uuid::Uuid::from_u128(2));
/// A screen capture that keeps uploading while no scene shows it.
const HIDDEN: SourceId = SourceId(uuid::Uuid::from_u128(3));
const BACKGROUND_RGBA: u32 = 0x1e23_2bff;
const OPAQUE: u8 = 255;
const BYTES_PER_PIXEL: usize = 4;
/// The second quality's bitrate, as a recording with its own quality would ask for.
const OWN_QUALITY_KBPS: u32 = 20_000;
const MEASURE: Duration = Duration::from_secs(10);
const SAMPLES: usize = 20;
/// Mapped frames held while encoding, fewer than the readback ring can hand out at once.
const HELD_FRAMES: usize = 4;
/// How long to wait for a mapped readback before treating the ring as exhausted.
const READBACK_TIMEOUT: Duration = Duration::from_secs(5);
const BENCH_NAME: &str = "bench";
const GROUP_1080P: &str = "recording_1080p60";
const GROUP_4K: &str = "recording_4k60";

/// What a frame of the scene feeds besides the program mixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Extra {
    None,
    HiddenCapture,
    Iso,
}

/// A synthetic two-source scene whose live picture changes and moves every frame.
struct Scene {
    compositor: Compositor,
    size: (u32, u32),
    camera: Vec<u8>,
    hidden: Vec<u8>,
    color: ColorSettings,
    frame: u32,
}

fn pixels(size: (u32, u32)) -> Vec<u8> {
    vec![0; size.0 as usize * size.1 as usize * BYTES_PER_PIXEL]
}

impl Scene {
    fn new(size: (u32, u32)) -> Option<Self> {
        let gpu = Gpu::headless().ok()?;
        let mut compositor = Compositor::new(gpu, size);
        let color = ColorSettings::default();
        compositor.set_output_color(&color);
        compositor.set_color(BACKGROUND, BACKGROUND_RGBA, size);
        Some(Self {
            compositor,
            size,
            camera: pixels(CAMERA),
            hidden: pixels(size),
            color,
            frame: 0,
        })
    }

    fn mix(&self, output: (u32, u32)) -> MixSettings {
        MixSettings {
            output,
            filter: DownscaleFilter::default(),
            color: self.color,
        }
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "synthetic picture values"
    )]
    fn render(&mut self, extra: Extra) {
        self.frame = self.frame.wrapping_add(1);
        let shade = (self.frame % 256) as u8;
        for (index, pixel) in self.camera.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (index % CAMERA.0 as usize) as u8;
            *pixel = [shade, x, shade ^ x, OPAQUE];
        }
        self.compositor.set_pixels(LIVE, CAMERA, &self.camera);
        if extra == Extra::HiddenCapture {
            self.hidden.fill(shade);
            self.compositor.set_pixels(HIDDEN, self.size, &self.hidden);
        }
        let offset = (self.frame % (self.size.0 - CAMERA.0)) as f32;
        let full = Rect {
            x: 0.0,
            y: 0.0,
            width: self.size.0 as f32,
            height: self.size.1 as f32,
        };
        let live = Rect {
            x: offset,
            y: CAMERA_TOP,
            width: CAMERA.0 as f32,
            height: CAMERA.1 as f32,
        };
        let draws = [
            Draw::stretched(BACKGROUND, full),
            Draw::stretched(LIVE, live),
        ];
        self.compositor.render(Canvas::Program, &draws);
    }

    /// Renders one frame and converts it for every mix, plus the live source on its own for
    /// ISO; the pictures come back in that order once each of them has been mapped.
    fn frames(&mut self, mixes: &[MixSettings], extra: Extra) -> Vec<Arc<dyn Picture>> {
        self.render(extra);
        let wanted = mixes.len() + usize::from(extra == Extra::Iso);
        let mut frames: Vec<Option<Arc<dyn Picture>>> = vec![None; wanted];
        let deadline = Instant::now() + READBACK_TIMEOUT;
        while Instant::now() < deadline {
            for (slot, mix) in frames.iter_mut().zip(mixes) {
                let readout = self.compositor.mix_output(Canvas::Program, mix);
                if slot.is_none() {
                    *slot = picture(readout);
                }
            }
            if extra == Extra::Iso {
                let readout = self.compositor.mix_source(LIVE, &self.color);
                if let Some(slot) = frames.last_mut().filter(|slot| slot.is_none()) {
                    *slot = picture(readout);
                }
            }
            self.compositor.end_frame();
            if frames.iter().all(Option::is_some) {
                return frames.into_iter().flatten().collect();
            }
            // The app records one conversion per frame tick; re-recording while a map is
            // still pending would flood the queue, so wait for the GPU instead.
            let _ = self
                .compositor
                .gpu()
                .device
                .poll(wgpu::PollType::wait_indefinitely());
        }
        panic!("readback ring stuck: every slot is still held");
    }

    fn frame(&mut self) -> Arc<dyn Picture> {
        let mix = self.mix(self.size);
        let mut frames = self.frames(&[mix], Extra::None);
        frames.swap_remove(0)
    }
}

fn picture(readout: Option<Readout>) -> Option<Arc<dyn Picture>> {
    readout
        .and_then(Readout::frame)
        .map(|frame| Arc::new(frame) as Arc<dyn Picture>)
}

fn encoder_settings(size: (u32, u32), encoder: VideoEncoderSettings) -> EncoderSettings {
    EncoderSettings {
        canvas: rollive_setup::OutputCanvas::Main,
        width: size.0,
        height: size.1,
        rate: FrameRate::new(FPS, 1),
        color: ColorSettings::default(),
        encoder,
        low_latency: false,
        dynamic: false,
    }
}

fn own_quality() -> VideoEncoderSettings {
    let mut encoder = VideoEncoderSettings::default();
    encoder.set_bitrate_kbps(OWN_QUALITY_KBPS);
    encoder
}

fn open(size: (u32, u32), encoder: VideoEncoderSettings) -> VideoEncoder {
    VideoEncoder::open(&encoder_settings(size, encoder)).expect("video encoder")
}

/// Encodes held frames round-robin, each with its own encoder, so only encoding is measured.
fn bench_encode(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    encoders: &mut [VideoEncoder],
    frames: &[Vec<Arc<dyn Picture>>],
) {
    let mut pts = 0_i64;
    group.bench_function(name, |b| {
        b.iter(|| {
            let held = &frames[usize::try_from(pts).unwrap_or(0) % frames.len()];
            pts += 1;
            for (encoder, frame) in encoders.iter_mut().zip(held) {
                black_box(encoder.encode(frame, pts).expect("encode"));
            }
        });
    });
}

fn held(scene: &mut Scene, mixes: &[MixSettings], extra: Extra) -> Vec<Vec<Arc<dyn Picture>>> {
    (0..HELD_FRAMES)
        .map(|_| scene.frames(mixes, extra))
        .collect()
}

fn configure(group: &mut BenchmarkGroup<'_, WallTime>) {
    group
        .throughput(Throughput::Elements(1))
        .measurement_time(MEASURE)
        .sample_size(SAMPLES);
}

fn recording_1080p(c: &mut Criterion) {
    let Some(mut scene) = Scene::new(FULL_HD) else {
        eprintln!("{GROUP_1080P}: no GPU adapter, skipped");
        return;
    };
    let mut group = c.benchmark_group(GROUP_1080P);
    configure(&mut group);
    let program = [scene.mix(FULL_HD)];

    group.bench_function("gpu_convert", |b| b.iter(|| black_box(scene.frame())));
    group.bench_function("gpu_convert_hidden_capture", |b| {
        b.iter(|| black_box(scene.frames(&program, Extra::HiddenCapture)));
    });
    group.bench_function("gpu_convert_iso", |b| {
        b.iter(|| black_box(scene.frames(&program, Extra::Iso)));
    });

    let frames = held(&mut scene, &program, Extra::None);
    let mut encoders = [open(FULL_HD, VideoEncoderSettings::default())];
    bench_encode(&mut group, "encode", &mut encoders, &frames);
    let mut encoders = [open(FULL_HD, EncoderId::X264.defaults())];
    bench_encode(&mut group, "encode_x264", &mut encoders, &frames);
    let shared: Vec<Vec<_>> = frames
        .iter()
        .map(|held| vec![Arc::clone(&held[0]), Arc::clone(&held[0])])
        .collect();
    let mut encoders = [
        open(FULL_HD, VideoEncoderSettings::default()),
        open(FULL_HD, own_quality()),
    ];
    bench_encode(&mut group, "encode_two_encoders", &mut encoders, &shared);
    drop((frames, shared));
    let frames = held(&mut scene, &program, Extra::Iso);
    let mut encoders = [
        open(FULL_HD, VideoEncoderSettings::default()),
        open(CAMERA, VideoEncoderSettings::default()),
    ];
    bench_encode(&mut group, "encode_iso", &mut encoders, &frames);
    drop(frames);

    let dir = tempfile::tempdir().expect("temp dir");
    let mut encoder = open(FULL_HD, VideoEncoderSettings::default());
    let plan = RecordingPlan {
        dir: dir.path().to_path_buf(),
        container: RecordingContainer::HybridMp4,
        split: SplitPolicy::NONE,
        titles: Vec::new(),
        comment: None,
        allow_spaces: true,
    };
    let mut recorder = Recorder::start(plan, vec![encoder.spec()], Box::new(|| BENCH_NAME.into()))
        .expect("recording file");
    let mut pts = 0_i64;
    group.bench_function("pipeline", |b| {
        b.iter(|| {
            let frame = scene.frame();
            pts += 1;
            for packet in encoder.encode(&frame, pts).expect("encode") {
                let packet = TrackPacket {
                    track: Track::Video,
                    packet: Arc::new(packet),
                };
                recorder.write(packet).expect("write");
            }
        });
    });
    group.finish();
    let _ = recorder.finish();
}

fn recording_4k(c: &mut Criterion) {
    let Some(mut scene) = Scene::new(UHD) else {
        eprintln!("{GROUP_4K}: no GPU adapter, skipped");
        return;
    };
    let mut group = c.benchmark_group(GROUP_4K);
    configure(&mut group);
    let program = [scene.mix(UHD)];
    let both = [scene.mix(UHD), scene.mix(FULL_HD)];

    group.bench_function("gpu_convert", |b| b.iter(|| black_box(scene.frame())));
    group.bench_function("gpu_convert_4k_and_1080p", |b| {
        b.iter(|| black_box(scene.frames(&both, Extra::None)));
    });

    let frames = held(&mut scene, &program, Extra::None);
    let mut encoders = [open(UHD, VideoEncoderSettings::default())];
    bench_encode(&mut group, "encode", &mut encoders, &frames);
    drop(frames);
    let frames = held(&mut scene, &both, Extra::None);
    let mut encoders = [
        open(UHD, own_quality()),
        open(FULL_HD, VideoEncoderSettings::default()),
    ];
    bench_encode(&mut group, "encode_4k_and_1080p", &mut encoders, &frames);
    group.finish();
}

criterion_group!(benches, recording_1080p, recording_4k);
criterion_main!(benches);

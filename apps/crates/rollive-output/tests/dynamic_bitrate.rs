mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use rollive_media::{Picture, VideoPlanes};
use rollive_output::{BitrateController, EncodedPacket, EncoderPool, VideoEncoder};
use rollive_setup::{ColorFormat, EncoderId, VideoEncoderSettings};
use support::{audio, request, subscribe, video, x264};

const CONFIGURED_KBPS: u32 = 1000;
const CONGESTED: Duration = Duration::from_millis(400);
const SLIGHT: Duration = Duration::from_millis(100);
const EMPTY: Duration = Duration::ZERO;
const SIZE: (u32, u32) = (320, 180);
const PHASE_FRAMES: i64 = 90;

fn at(start: Instant, ms: u64) -> Instant {
    start + Duration::from_millis(ms)
}

#[test]
fn a_congested_queue_lowers_the_bitrate_by_a_fifth_down_to_the_floor() {
    let start = Instant::now();
    let mut controller = BitrateController::new(CONFIGURED_KBPS);
    assert_eq!(controller.update(SLIGHT, start), None);
    assert_eq!(controller.update(CONGESTED, start), Some(800));
    assert_eq!(controller.update(CONGESTED, at(start, 500)), None);
    assert_eq!(controller.update(CONGESTED, at(start, 1000)), Some(640));
    let lowest = (2..20)
        .filter_map(|step| controller.update(CONGESTED, at(start, step * 1000)))
        .last();
    assert_eq!(lowest, Some(300));
    assert_eq!(controller.current_kbps(), 300);
}

#[test]
fn an_empty_queue_wins_the_bitrate_back_in_steps() {
    let start = Instant::now();
    let mut controller = BitrateController::new(CONFIGURED_KBPS);
    controller.update(CONGESTED, start);
    assert_eq!(controller.update(EMPTY, at(start, 1000)), None);
    assert_eq!(controller.update(EMPTY, at(start, 5000)), None);
    assert_eq!(controller.update(EMPTY, at(start, 6000)), Some(850));
    assert_eq!(controller.update(EMPTY, at(start, 9000)), None);
    assert_eq!(controller.update(SLIGHT, at(start, 10_000)), None);
    assert_eq!(controller.update(EMPTY, at(start, 11_000)), None);
    assert_eq!(controller.update(EMPTY, at(start, 16_000)), Some(900));
    let highest = (17..60)
        .filter_map(|s| controller.update(EMPTY, at(start, s * 5000)))
        .last();
    assert_eq!(highest, Some(CONFIGURED_KBPS));
    assert_eq!(controller.update(EMPTY, at(start, 400_000)), None);
}

#[test]
fn a_dynamic_stream_gets_its_own_encoder_and_bitrate_handle() {
    let pool = EncoderPool::default();
    let shared = video(64, 36, x264(500));
    let dynamic = rollive_output::EncoderSettings {
        dynamic: true,
        ..shared.clone()
    };
    let (recording, _) = subscribe(&pool, &request(Some(shared), vec![audio(0, 160)]));
    let (stream, _) = subscribe(&pool, &request(Some(dynamic), vec![audio(0, 160)]));
    assert_eq!((pool.video_encoders(), pool.audio_encoders()), (2, 1));
    assert!(recording.bitrate().is_none());
    let target = stream.bitrate().unwrap();
    assert_eq!(target.requested(), None);
    target.set(300);
    assert_eq!(target.requested(), Some(300));
}

/// Noise, so every frame costs whatever bitrate the encoder allows.
fn noise(seed: u64) -> Arc<dyn Picture> {
    let mut rng = fastrand::Rng::with_seed(seed);
    let shapes = ColorFormat::Nv12.planes(SIZE.0, SIZE.1);
    Arc::new(VideoPlanes {
        width: SIZE.0,
        height: SIZE.1,
        planes: shapes
            .iter()
            .map(|s| (0..s.len()).map(|_| rng.u8(..)).collect())
            .collect(),
    })
}

fn bytes(packets: &[EncodedPacket]) -> usize {
    packets.iter().map(|p| p.packet.size()).sum()
}

/// Bytes of the second half of each phase: before the change and after it.
fn encode_around_change(encoder: &mut VideoEncoder, kbps: u32) -> (usize, usize, Vec<i64>) {
    let mut halves = [0, 0];
    let mut dts = Vec::new();
    for pts in 0..PHASE_FRAMES * 2 {
        if pts == PHASE_FRAMES {
            encoder.set_bitrate(kbps);
        }
        let packets = encoder.encode(&noise(pts.unsigned_abs()), pts).unwrap();
        dts.extend(packets.iter().filter_map(|p| p.packet.dts()));
        let phase = usize::from(pts >= PHASE_FRAMES);
        if pts % PHASE_FRAMES >= PHASE_FRAMES / 2 {
            halves[phase] += bytes(&packets);
        }
    }
    (halves[0], halves[1], dts)
}

#[test]
fn x264_takes_a_lower_bitrate_without_reopening() {
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, x264(2000))).unwrap();
    let (before, after, dts) = encode_around_change(&mut encoder, 300);
    assert!(after * 3 < before, "{before} → {after}");
    assert!(dts.windows(2).all(|w| w[0] < w[1]), "{dts:?}");
}

#[test]
fn videotoolbox_reopens_at_a_lower_bitrate_on_a_keyframe() {
    if !rollive_output::available_encoders().contains(&EncoderId::VideoToolboxH264) {
        return;
    }
    let mut settings = EncoderId::VideoToolboxH264.defaults();
    settings.set_bitrate_kbps(8000);
    if let VideoEncoderSettings::VideoToolbox(vt) = &mut settings {
        vt.keyint_s = 1;
    }
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, settings)).unwrap();
    let (before, after, dts) = encode_around_change(&mut encoder, 2000);
    assert!(after * 2 < before, "{before} → {after}");
    assert!(dts.windows(2).all(|w| w[0] < w[1]), "{dts:?}");
}

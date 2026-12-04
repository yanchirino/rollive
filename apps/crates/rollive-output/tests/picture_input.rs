mod support;

use std::sync::Arc;

use ffmpeg_next::codec::context::Context;
use ffmpeg_next::frame;
use rollive_media::{Picture, PlaneRows, VideoPlanes};
use rollive_output::{EncoderPool, KeyedPicture, VideoEncoder};
use rollive_setup::ColorFormat;
use support::{key, request, subscribe, video, x264};

const SIZE: (u32, u32) = (128, 72);
const STRIDE: usize = 256;
const ALIGN: usize = 64;
const SHADE: u8 = 200;
const NEUTRAL: u8 = 128;
const PADDING: u8 = 0;
const TOLERANCE: i16 = 4;

/// NV12 planes with padded rows, like a mapped readback, starting `skew` bytes past a 64-byte
/// boundary.
#[derive(Debug)]
struct Strided {
    planes: Vec<(Vec<u8>, usize)>,
}

impl Strided {
    fn new(skew: usize) -> Self {
        let planes = ColorFormat::Nv12
            .planes(SIZE.0, SIZE.1)
            .iter()
            .enumerate()
            .map(|(index, shape)| {
                let value = if index == 0 { SHADE } else { NEUTRAL };
                let mut bytes = vec![PADDING; STRIDE * shape.height as usize + ALIGN * 2];
                let start = bytes.as_ptr().align_offset(ALIGN) + skew;
                for line in bytes[start..]
                    .chunks_mut(STRIDE)
                    .take(shape.height as usize)
                {
                    line[..shape.row_bytes()].fill(value);
                }
                (bytes, start)
            })
            .collect();
        Self { planes }
    }
}

impl Picture for Strided {
    fn size(&self) -> (u32, u32) {
        SIZE
    }

    fn plane(&self, index: usize, _row: usize) -> Option<PlaneRows<'_>> {
        let (bytes, start) = self.planes.get(index)?;
        Some(PlaneRows {
            data: &bytes[*start..],
            stride: STRIDE,
        })
    }
}

/// The luma rows of the first picture decoded back from encoding `picture` a few times.
fn round_trip(picture: &Arc<dyn Picture>) -> Vec<u8> {
    let mut encoder = VideoEncoder::open(&video(SIZE.0, SIZE.1, x264(4000))).unwrap();
    let mut packets = Vec::new();
    for pts in 0..3 {
        packets.extend(encoder.encode(picture, pts).unwrap());
    }
    packets.extend(encoder.flush().unwrap());
    let mut decoder = Context::from_parameters(encoder.spec().parameters)
        .unwrap()
        .decoder()
        .video()
        .unwrap();
    drop(encoder);
    let mut shown = frame::Video::empty();
    for packet in &packets {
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

fn flat(luma: &[u8]) -> bool {
    luma.len() == (SIZE.0 * SIZE.1) as usize
        && luma
            .iter()
            .all(|&y| (i16::from(y) - i16::from(SHADE)).abs() <= TOLERANCE)
}

#[test]
fn aligned_padded_pictures_encode_in_place_and_are_released() {
    let picture: Arc<dyn Picture> = Arc::new(Strided::new(0));
    assert!(flat(&round_trip(&picture)));
    assert_eq!(Arc::strong_count(&picture), 1);
}

#[test]
fn misaligned_pictures_are_copied_once() {
    let picture: Arc<dyn Picture> = Arc::new(Strided::new(1));
    assert!(flat(&round_trip(&picture)));
    assert_eq!(Arc::strong_count(&picture), 1);
}

#[test]
fn tight_planes_still_encode() {
    let shapes = ColorFormat::Nv12.planes(SIZE.0, SIZE.1);
    let picture: Arc<dyn Picture> = Arc::new(VideoPlanes {
        width: SIZE.0,
        height: SIZE.1,
        planes: shapes
            .iter()
            .enumerate()
            .map(|(i, s)| vec![if i == 0 { SHADE } else { NEUTRAL }; s.len()])
            .collect(),
    });
    assert!(flat(&round_trip(&picture)));
}

#[test]
fn frames_the_render_could_not_hand_over_count_as_skipped() {
    let pool = EncoderPool::default();
    pool.skip_video();
    assert_eq!(pool.stats().total_frames, 0);
    let (subscription, _inbox) = subscribe(
        &pool,
        &request(Some(video(SIZE.0, SIZE.1, x264(500))), Vec::new()),
    );
    pool.push_video(KeyedPicture::new(key(SIZE), Strided::new(0)));
    pool.skip_video();
    let stats = pool.stats();
    assert_eq!((stats.total_frames, stats.skipped_frames), (2, 1));
    drop(subscription);
}

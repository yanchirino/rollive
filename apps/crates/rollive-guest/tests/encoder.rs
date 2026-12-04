use rollive_guest::media::{FEED_SIZE, FeedEncoder, OpusEncoder, VideoCodec, VideoDecoder};
use rollive_media::Frame;

#[test]
fn mix_minus_is_cut_into_20ms_opus_packets() {
    let mut encoder = OpusEncoder::new().unwrap();
    assert_eq!(encoder.encode(&[0.0; 100]).len(), 0);
    let packets = encoder.encode(&vec![0.1; 960 * 2 * 3]);
    assert!(packets.len() >= 2);
    assert!(packets.iter().all(|(_, d)| d.as_millis() == 20));
}

#[test]
fn return_feed_is_vp8_a_guest_can_decode() {
    let mut encoder = FeedEncoder::new().unwrap();
    let program = Frame {
        width: 320,
        height: 180,
        rgba: vec![200; 320 * 180 * 4],
    };
    let mut decoder = VideoDecoder::new(VideoCodec::Vp8).unwrap();
    let picture = (0..3)
        .flat_map(|_| encoder.encode(&program))
        .filter_map(|(data, _)| decoder.decode(&data))
        .last()
        .unwrap();
    assert_eq!((picture.width, picture.height), FEED_SIZE);
    let odd = Frame {
        width: 2,
        height: 2,
        rgba: vec![0; 16],
    };
    let _ = encoder.encode(&odd);
}

#[test]
fn return_feed_follows_the_wall_clock_without_lookahead() {
    use std::time::{Duration, Instant};

    let mut encoder = FeedEncoder::new().unwrap();
    let program = Frame {
        width: 64,
        height: 36,
        rgba: vec![90; 64 * 36 * 4],
    };
    let start = Instant::now();
    assert_eq!(encoder.encode_at(&program, start).len(), 1);
    assert_eq!(
        encoder
            .encode_at(&program, start + Duration::from_millis(10))
            .len(),
        0
    );
    let late = encoder.encode_at(&program, start + Duration::from_millis(80));
    assert_eq!(
        late.last().map(|(_, d)| *d),
        Some(Duration::from_millis(80))
    );
}

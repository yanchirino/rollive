mod support;

use ffmpeg_next::format::{Sample, sample};
use rollive_guest::media::{AudioDecoder, VideoCodec, VideoDecoder};
use support::encode::{encode_opus, encode_vp8};

#[test]
fn vp8_decodes_to_rgba_frames() {
    let mut decoder = VideoDecoder::new(VideoCodec::Vp8).unwrap();
    let frames: Vec<_> = encode_vp8(64, 48)
        .iter()
        .filter_map(|p| decoder.decode(p))
        .collect();
    let frame = frames.last().unwrap();
    assert_eq!((frame.width, frame.height), (64, 48));
    assert_eq!(frame.rgba.len(), 64 * 48 * 4);
    assert!(decoder.decode(&[1, 2, 3]).is_none());
}

#[test]
fn every_guest_codec_has_a_decoder() {
    for codec in [VideoCodec::Vp8, VideoCodec::Vp9, VideoCodec::H264] {
        assert!(VideoDecoder::new(codec).is_ok());
    }
}

#[test]
fn opus_decodes_to_interleaved_stereo() {
    let _ = Sample::F32(sample::Type::Packed);
    let mut decoder = AudioDecoder::new().unwrap();
    let samples: Vec<f32> = encode_opus()
        .iter()
        .flat_map(|p| decoder.decode(p))
        .collect();
    assert_ne!(samples.len(), 0);
    assert_eq!(samples.len() % 2, 0);
    assert_eq!(decoder.decode(&[]).len(), 0);
}

#[test]
fn a_guest_picture_keeps_its_size_while_the_browser_lowers_the_resolution() {
    let mut decoder = VideoDecoder::new(VideoCodec::Vp8).unwrap();
    let mut last = |width, height| {
        encode_vp8(width, height)
            .iter()
            .filter_map(|p| decoder.decode(p))
            .last()
            .map(|f| (f.width, f.height, f.rgba.len()))
            .unwrap()
    };
    assert_eq!(last(64, 48), (64, 48, 64 * 48 * 4));
    assert_eq!(last(32, 24), (64, 48, 64 * 48 * 4));
    assert_eq!(last(48, 48), (48, 48, 48 * 48 * 4));
}

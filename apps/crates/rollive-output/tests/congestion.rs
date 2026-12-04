use ffmpeg_next::{Packet, Rational, codec, encoder, format::Pixel, frame};
use std::sync::Arc;

use rollive_output::{DropThresholds, EncodedPacket, NalPriority, PacketQueue, Track, TrackPacket};

const MS: Rational = Rational(1, 1000);

fn annex_b(headers: &[u8]) -> Vec<u8> {
    headers
        .iter()
        .flat_map(|h| [0, 0, 0, 1, *h, 0xAA])
        .collect()
}

fn length_prefixed(headers: &[u8]) -> Vec<u8> {
    headers
        .iter()
        .flat_map(|h| [0, 0, 0, 2, *h, 0xAA])
        .collect()
}

#[test]
fn h264_priority_is_the_highest_nal_ref_idc() {
    let h264 = codec::Id::H264;
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x67, 0x65]), true),
        NalPriority::Highest
    );
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x09, 0x41]), false),
        NalPriority::High
    );
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x26]), false),
        NalPriority::Low
    );
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x21]), false),
        NalPriority::High
    );
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x25]), false),
        NalPriority::Highest
    );
    assert_eq!(
        NalPriority::of(h264, &annex_b(&[0x01]), false),
        NalPriority::Disposable
    );
    assert_eq!(
        NalPriority::of(h264, &length_prefixed(&[0x41]), false),
        NalPriority::High
    );
    assert_eq!(
        NalPriority::of(h264, &[0, 0, 1, 0x01, 0xAA], false),
        NalPriority::Disposable
    );
    assert_eq!(NalPriority::of(h264, &[], true), NalPriority::Highest);
}

#[test]
fn hevc_priority_follows_the_nal_type() {
    let hevc = codec::Id::HEVC;
    let irap = 19 << 1;
    let trail_r = 1 << 1;
    let trail_n = 0;
    assert_eq!(
        NalPriority::of(hevc, &annex_b(&[irap]), true),
        NalPriority::Highest
    );
    assert_eq!(
        NalPriority::of(hevc, &annex_b(&[trail_r]), false),
        NalPriority::High
    );
    assert_eq!(
        NalPriority::of(hevc, &annex_b(&[trail_n]), false),
        NalPriority::Disposable
    );
    assert_eq!(
        NalPriority::of(hevc, &annex_b(&[34 << 1]), false),
        NalPriority::Disposable
    );
}

#[test]
fn codecs_without_nal_headers_rank_by_keyframe() {
    let av1 = codec::Id::AV1;
    assert_eq!(NalPriority::of(av1, &[1, 2], true), NalPriority::Highest);
    assert_eq!(NalPriority::of(av1, &[1, 2], false), NalPriority::High);
}

#[test]
fn real_encoders_mark_keyframes_highest() {
    ffmpeg_next::init().unwrap();
    for name in ["libx264", "h264_videotoolbox"] {
        let Some(codec) = encoder::find_by_name(name) else {
            continue;
        };
        let mut video = codec::context::Context::new_with_codec(codec)
            .encoder()
            .video()
            .unwrap();
        video.set_width(320);
        video.set_height(240);
        video.set_format(Pixel::YUV420P);
        video.set_time_base(Rational(1, 30));
        video.set_gop(10);
        let Ok(mut opened) = video.open_as(codec) else {
            continue;
        };
        let mut picture = frame::Video::new(Pixel::YUV420P, 320, 240);
        let mut priorities = Vec::new();
        let mut packet = Packet::empty();
        for pts in 0..20 {
            picture.set_pts(Some(pts));
            opened.send_frame(&picture).unwrap();
            while opened.receive_packet(&mut packet).is_ok() {
                let data = packet.data().unwrap_or_default();
                priorities.push((
                    packet.is_key(),
                    NalPriority::of(codec::Id::H264, data, false),
                ));
            }
        }
        opened.send_eof().unwrap();
        while opened.receive_packet(&mut packet).is_ok() {
            let data = packet.data().unwrap_or_default();
            priorities.push((
                packet.is_key(),
                NalPriority::of(codec::Id::H264, data, false),
            ));
        }
        assert!(!priorities.is_empty(), "{name} produced no packets");
        for (key, priority) in priorities {
            if key {
                assert_eq!(priority, NalPriority::Highest, "{name} keyframe");
            }
        }
    }
}

fn packet(track: Track, dts_ms: i64, key: bool, priority: NalPriority) -> TrackPacket {
    let mut packet = Packet::new(4);
    packet.set_dts(Some(dts_ms));
    packet.set_pts(Some(dts_ms));
    if key {
        packet.set_flags(ffmpeg_next::packet::Flags::KEY);
    }
    TrackPacket {
        track,
        packet: Arc::new(EncodedPacket {
            packet,
            time_base: MS,
            priority,
        }),
    }
}

fn video(dts_ms: i64, priority: NalPriority) -> TrackPacket {
    packet(
        Track::Video,
        dts_ms,
        priority == NalPriority::Highest,
        priority,
    )
}

fn drain(queue: &mut PacketQueue) -> Vec<(Track, NalPriority)> {
    std::iter::from_fn(|| queue.pop())
        .map(|p| (p.track, p.packet.priority))
        .collect()
}

#[test]
fn small_buffers_are_never_dropped() {
    let mut queue = PacketQueue::new(DropThresholds::default());
    for i in 0..4 {
        queue.push(video(i * 1000, NalPriority::Disposable));
    }
    assert_eq!(queue.len(), 4);
    assert_eq!(queue.dropped(), 0);
}

#[test]
fn bframes_go_first_and_audio_and_keyframes_stay() {
    let mut queue = PacketQueue::new(DropThresholds::default());
    queue.push(video(0, NalPriority::Highest));
    queue.push(packet(Track::Audio(0), 0, false, NalPriority::Highest));
    queue.push(video(100, NalPriority::High));
    queue.push(video(200, NalPriority::Disposable));
    queue.push(video(300, NalPriority::High));
    queue.push(video(900, NalPriority::High));
    queue.push(video(950, NalPriority::High));
    assert_eq!(queue.dropped(), 1);
    let left = drain(&mut queue);
    assert!(left.contains(&(Track::Audio(0), NalPriority::Highest)));
    assert!(left.contains(&(Track::Video, NalPriority::Highest)));
    assert!(!left.contains(&(Track::Video, NalPriority::Disposable)));
    assert_eq!(left.len(), 6);
}

#[test]
fn pframes_go_past_their_threshold_and_video_waits_for_a_keyframe() {
    let mut queue = PacketQueue::new(DropThresholds::default());
    queue.push(video(0, NalPriority::Highest));
    queue.push(packet(Track::Audio(0), 10, false, NalPriority::Highest));
    for i in 1..=5 {
        queue.push(video(i * 100, NalPriority::High));
    }
    queue.push(video(1200, NalPriority::High));
    assert_eq!(queue.dropped(), 0);
    queue.push(video(1300, NalPriority::High));
    assert_eq!(queue.dropped(), 7);
    queue.push(video(1350, NalPriority::High));
    assert_eq!(queue.dropped(), 8);
    queue.push(video(1400, NalPriority::Highest));
    queue.push(video(1500, NalPriority::High));
    assert_eq!(queue.dropped(), 8);
    let left = drain(&mut queue);
    assert_eq!(
        left,
        [
            (Track::Video, NalPriority::Highest),
            (Track::Audio(0), NalPriority::Highest),
            (Track::Video, NalPriority::Highest),
            (Track::Video, NalPriority::High),
        ]
    );
}

#[test]
fn the_pframe_threshold_stays_200_ms_above_the_bframe_one() {
    let thresholds = DropThresholds {
        bframes_ms: 800,
        pframes_ms: 850,
    };
    let mut queue = PacketQueue::new(thresholds);
    queue.push(video(0, NalPriority::Highest));
    for i in 1..=5 {
        queue.push(video(i * 100, NalPriority::High));
    }
    for dts in [950, 1000, 1150] {
        queue.push(video(dts, NalPriority::High));
    }
    assert_eq!(queue.dropped(), 0);
    queue.push(video(1250, NalPriority::High));
    assert!(queue.dropped() > 0);
    assert!(!queue.is_empty());
}

#[test]
fn congestion_is_buffered_video_over_the_drop_threshold() {
    let mut queue = PacketQueue::new(DropThresholds::default());
    assert!(queue.congestion().abs() < f32::EPSILON);
    queue.push(packet(Track::Audio(0), 0, false, NalPriority::Highest));
    assert!(queue.congestion().abs() < f32::EPSILON);
    queue.push(video(0, NalPriority::Highest));
    queue.push(video(350, NalPriority::High));
    assert!((queue.congestion() - 0.5).abs() < 1e-6);
    assert_eq!(queue.buffered_us(), 350_000);
    queue.push(video(2000, NalPriority::Highest));
    assert!((queue.congestion() - 1.0).abs() < f32::EPSILON);
}

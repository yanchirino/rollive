#![allow(
    dead_code,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "shared by several test binaries; test signal generation"
)]

use std::f32::consts::TAU;
use std::net::{TcpListener, UdpSocket};
use std::thread;
use std::time::Duration;

use ffmpeg_next::{format, media};
use rollive_media::VideoPlanes;
use rollive_output::{
    AudioCodec, AudioEncoderSettings, EncoderPool, EncoderSettings, Inbox, InboxItem, KeyedPicture,
    LinkOptions, OutputRequest, PictureKey, PoolEvent, Subscription, TrackPacket,
};
use rollive_setup::{
    ColorFormat, ColorSettings, FrameRate, ReconnectSettings, VideoEncoderSettings, X264Preset,
    X264Settings,
};

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
pub const FPS: u32 = 30;
/// Room for a small encoder to keep up, so tests never skip frames.
pub const FRAME_GAP: Duration = Duration::from_millis(3);
/// Tests read their packets after pumping, so the inbox must hold all of them.
pub const ROOMY_MS: u64 = 600_000;

pub fn x264(kbps: u32) -> VideoEncoderSettings {
    VideoEncoderSettings::X264(X264Settings {
        bitrate_kbps: kbps,
        preset: X264Preset::Ultrafast,
        keyint_s: 1,
        ..X264Settings::default()
    })
}

pub fn video(width: u32, height: u32, encoder: VideoEncoderSettings) -> EncoderSettings {
    EncoderSettings {
        canvas: rollive_setup::OutputCanvas::Main,
        width,
        height,
        rate: FrameRate::new(FPS, 1),
        color: ColorSettings::default(),
        encoder,
        low_latency: false,
        dynamic: false,
    }
}

/// The pictures an encoder made by [`video`] at `size` reads.
pub fn key(size: (u32, u32)) -> PictureKey {
    PictureKey {
        canvas: rollive_setup::OutputCanvas::Main,
        size,
        color: ColorSettings::default(),
    }
}

/// A picture of [`planes`] for the encoders of its size.
pub fn keyed(size: (u32, u32), shade: u8) -> Option<KeyedPicture> {
    KeyedPicture::new(key(size), planes(size.0, size.1, shade))
}

pub fn audio(track: usize, kbps: u32) -> AudioEncoderSettings {
    AudioEncoderSettings {
        track,
        kbps,
        sample_rate: SAMPLE_RATE,
        channels: CHANNELS,
        codec: AudioCodec::Aac,
    }
}

pub fn opus(track: usize, kbps: u32) -> AudioEncoderSettings {
    AudioEncoderSettings {
        codec: AudioCodec::Opus,
        ..audio(track, kbps)
    }
}

pub fn request(video: Option<EncoderSettings>, audio: Vec<AudioEncoderSettings>) -> OutputRequest {
    OutputRequest { video, audio }
}

/// A flat NV12 picture with a moving shade so frames differ.
pub fn planes(width: u32, height: u32, shade: u8) -> VideoPlanes {
    let shapes = ColorFormat::Nv12.planes(width, height);
    VideoPlanes {
        width,
        height,
        planes: shapes
            .iter()
            .enumerate()
            .map(|(i, s)| vec![if i == 0 { shade } else { 128 }; s.len()])
            .collect(),
    }
}

pub fn tone(seconds: f32) -> Vec<f32> {
    let frames = (SAMPLE_RATE as f32 * seconds) as usize;
    (0..frames)
        .flat_map(|i| {
            let v = (TAU * 440.0 * i as f32 / SAMPLE_RATE as f32).sin() * 0.3;
            [v, v]
        })
        .collect()
}

/// Pushes `frames` video frames, each with its share of audio on `tracks` mixed tracks.
pub fn pump(pool: &EncoderPool, size: (u32, u32), frames: u32, tracks: usize) {
    let block = tone(1.0 / FPS as f32);
    for i in 0..frames {
        pool.push_video(keyed(size, (i * 7) as u8));
        pool.push_audio(&vec![block.clone(); tracks]);
        thread::sleep(FRAME_GAP);
    }
}

pub fn subscribe(pool: &EncoderPool, request: &OutputRequest) -> (Subscription, Inbox<()>) {
    let inbox = Inbox::new(ROOMY_MS);
    (pool.subscribe(request, &inbox).unwrap(), inbox)
}

/// Every packet received so far.
pub fn packets(inbox: &Inbox<()>) -> Vec<TrackPacket> {
    inbox
        .drain()
        .into_iter()
        .filter_map(|item| match item {
            InboxItem::Event(PoolEvent::Packet(p)) => Some(p),
            _ => None,
        })
        .collect()
}

/// A shared packet holding `data` on `track`, stamped `at` in `time_base`.
pub fn track_packet(
    track: rollive_output::Track,
    data: &[u8],
    at: i64,
    time_base: ffmpeg_next::Rational,
    priority: rollive_output::NalPriority,
) -> TrackPacket {
    let mut packet = ffmpeg_next::Packet::copy(data);
    packet.set_pts(Some(at));
    packet.set_dts(Some(at));
    TrackPacket {
        track,
        packet: std::sync::Arc::new(rollive_output::EncodedPacket {
            packet,
            time_base,
            priority,
        }),
    }
}

/// `(video streams, audio streams, seconds)` of a media file as libav reads it.
pub fn streams(path: &std::path::Path) -> (usize, usize, f64) {
    let input = format::input(path).unwrap();
    let count = |kind| {
        input
            .streams()
            .filter(|s| s.parameters().medium() == kind)
            .count()
    };
    let seconds = input.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE);
    (
        count(media::Type::Video),
        count(media::Type::Audio),
        seconds,
    )
}

/// Packets libav reads back from `path`, per stream index.
pub fn packet_counts(path: &std::path::Path) -> Vec<usize> {
    let mut input = format::input(path).unwrap();
    let mut counts = vec![0; input.streams().count()];
    for (stream, _) in input.packets() {
        counts[stream.index()] += 1;
    }
    counts
}

/// Link options that retry a lost destination after one second.
pub fn quick_retry() -> LinkOptions {
    LinkOptions {
        reconnect: ReconnectSettings {
            retry_delay_s: 1,
            ..ReconnectSettings::default()
        },
        ..LinkOptions::default()
    }
}

const LOCALHOST_ANY_PORT: &str = "127.0.0.1:0";

pub fn free_tcp_port() -> u16 {
    TcpListener::bind(LOCALHOST_ANY_PORT)
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

pub fn free_udp_port() -> u16 {
    UdpSocket::bind(LOCALHOST_ANY_PORT)
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

mod support;

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use ffmpeg_next::{format, media};
use futures_util::StreamExt;
use rollive_output::{
    DropThresholds, EncoderPool, LinkEndpoint, LinkOptions, LinkState, LinkStatus, LinkTarget,
    SrtEndpoint, Streamer,
};
use srt_tokio::SrtSocket;
use support::{
    audio, free_udp_port, opus, packets, pump, quick_retry, request, subscribe, video, x264,
};
use tokio::time::timeout;

const SIZE: (u32, u32) = (160, 90);
const WAIT: Duration = Duration::from_secs(10);
const LISTEN_TIMEOUT: Duration = Duration::from_secs(8);
const PASSPHRASE: &str = "correct horse battery";
const STREAM_ID: &str = "publish:live/rollive";
const LATENCY: Duration = Duration::from_millis(120);
const TS_PACKET: usize = 188;
const SYNC_BYTE: u8 = 0x47;
const WANTED_BYTES: usize = 60_000;
const FRAME: Duration = Duration::from_millis(30);

fn endpoint(port: u16, passphrase: &str) -> SrtEndpoint {
    SrtEndpoint {
        url: format!("srt://127.0.0.1:{port}"),
        stream_id: STREAM_ID.into(),
        passphrase: passphrase.into(),
        latency: LATENCY,
    }
}

/// An encrypted SRT listener collecting up to `WANTED_BYTES`; returns the caller's stream id and
/// the bytes it received.
fn listen(port: u16) -> mpsc::Receiver<(Option<String>, Vec<u8>)> {
    let (sender, received) = mpsc::channel();
    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let listener = SrtSocket::builder()
                .latency(LATENCY)
                .encryption(16, PASSPHRASE)
                .listen_on(port);
            let Ok(Ok(mut socket)) = timeout(LISTEN_TIMEOUT, listener).await else {
                let _ = sender.send((None, Vec::new()));
                return;
            };
            let stream_id = socket.settings().stream_id.clone();
            let mut bytes = Vec::new();
            while bytes.len() < WANTED_BYTES {
                match timeout(LISTEN_TIMEOUT, socket.next()).await {
                    Ok(Some(Ok((_, data)))) => bytes.extend_from_slice(&data),
                    _ => break,
                }
            }
            let _ = sender.send((stream_id, bytes));
        });
    });
    received
}

#[test]
fn srt_carries_encrypted_mpeg_ts_with_the_stream_id() {
    let port = free_udp_port();
    let received = listen(port);
    thread::sleep(Duration::from_millis(200));
    let pool = EncoderPool::default();
    let wanted = request(
        Some(video(SIZE.0, SIZE.1, x264(400))),
        vec![audio(0, 128), opus(0, 96)],
    );
    let (subscription, events) = subscribe(&pool, &wanted);
    let targets = vec![LinkTarget {
        endpoint: LinkEndpoint::Srt(endpoint(port, PASSPHRASE)),
        vod: false,
    }];
    let mut streamer = Streamer::start(subscription.specs(), targets, quick_retry());
    let start = Instant::now();
    let mut live = false;
    let mut result = None;
    while start.elapsed() < WAIT && result.is_none() {
        pump(&pool, SIZE, 3, 1);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        live |= streamer.statuses().remove(0).state == LinkState::Live;
        result = received.try_recv().ok();
        thread::sleep(Duration::from_millis(20));
    }
    assert!(live);
    let (stream_id, bytes) = result.unwrap();
    streamer.finish();
    drop(subscription);
    assert_eq!(stream_id.as_deref(), Some(STREAM_ID));
    assert!(bytes.len() >= WANTED_BYTES, "got {} bytes", bytes.len());
    assert!(bytes.chunks(TS_PACKET).all(|p| p[0] == SYNC_BYTE));
    let file = tempfile::NamedTempFile::with_suffix(".ts").unwrap();
    std::fs::write(file.path(), &bytes).unwrap();
    let input = format::input(file.path()).unwrap();
    let kinds: Vec<_> = input.streams().map(|s| s.parameters().medium()).collect();
    assert_eq!(
        kinds,
        [media::Type::Video, media::Type::Audio],
        "AAC only, no Opus"
    );
}

#[test]
fn malformed_srt_destinations_fail_without_retrying() {
    let short = endpoint(free_udp_port(), "short");
    let mut no_port = endpoint(0, "");
    no_port.url = "srt://example.com".into();
    let mut wrong_scheme = endpoint(9000, "");
    wrong_scheme.url = "rtmp://127.0.0.1:9000".into();
    for srt in [&short, &no_port, &wrong_scheme] {
        assert!(!srt.is_valid() || srt.url.starts_with("rtmp"), "{srt:?}");
    }
    let targets = [short, no_port, wrong_scheme]
        .into_iter()
        .map(|srt| LinkTarget {
            endpoint: LinkEndpoint::Srt(srt),
            vod: false,
        })
        .collect();
    let streamer = Streamer::start(&[], targets, quick_retry());
    let start = Instant::now();
    while start.elapsed() < WAIT
        && !streamer
            .statuses()
            .iter()
            .all(|s| s.state == LinkState::Failed)
    {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        streamer
            .statuses()
            .iter()
            .all(|s| s.state == LinkState::Failed)
    );
    streamer.finish();
}

#[test]
fn srt_addresses_and_secrets_are_read_safely() {
    let mut srt = endpoint(9000, PASSPHRASE);
    assert_eq!(srt.address(), Some("127.0.0.1:9000"));
    assert!(srt.encrypted() && srt.is_valid());
    srt.url = "SRT://ingest.example.com:7001/app?latency=200".into();
    assert_eq!(srt.address(), Some("ingest.example.com:7001"));
    srt.url = "srt://:7001".into();
    assert_eq!(srt.address(), None);
    srt.url = "srt://host:port".into();
    assert_eq!(srt.address(), None);
    srt.passphrase.clear();
    srt.url = "srt://host:1".into();
    assert!(!srt.encrypted() && srt.is_valid());
    let debug = format!("{:?}", endpoint(1, PASSPHRASE));
    assert!(!debug.contains(PASSPHRASE));
    let link = format!("{:?}", LinkEndpoint::Srt(endpoint(1, PASSPHRASE)));
    assert!(!link.contains(PASSPHRASE) && link.contains("Srt"));
}

/// A listener that reads `reads` payloads, then stalls without reading for `stall`.
fn stalling_listener(port: u16, reads: usize, stall: Duration) {
    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async move {
            let listener = SrtSocket::builder().latency(LATENCY).listen_on(port);
            let Ok(Ok(mut socket)) = timeout(LISTEN_TIMEOUT, listener).await else {
                return;
            };
            for _ in 0..reads {
                if !matches!(
                    timeout(LISTEN_TIMEOUT, socket.next()).await,
                    Ok(Some(Ok(_)))
                ) {
                    return;
                }
            }
            std::thread::sleep(stall);
        });
    });
}

/// Streams paced video to a listener that stops reading after `reads` payloads; returns the
/// link's status once it drops packets or after `duration`.
fn stream_to_listener(reads: usize, duration: Duration, options: LinkOptions) -> LinkStatus {
    let port = free_udp_port();
    stalling_listener(port, reads, WAIT);
    thread::sleep(Duration::from_millis(200));
    let pool = EncoderPool::default();
    let wanted = request(Some(video(SIZE.0, SIZE.1, x264(800))), vec![audio(0, 128)]);
    let (subscription, events) = subscribe(&pool, &wanted);
    let mut srt = endpoint(port, "");
    srt.passphrase.clear();
    let targets = vec![LinkTarget {
        endpoint: LinkEndpoint::Srt(srt),
        vod: false,
    }];
    let mut streamer = Streamer::start(subscription.specs(), targets, options);
    let start = Instant::now();
    let mut status = LinkStatus::default();
    while start.elapsed() < duration {
        pump(&pool, SIZE, 1, 1);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        status = streamer.statuses().remove(0);
        if status.dropped_packets > 0 {
            break;
        }
        thread::sleep(FRAME);
    }
    streamer.finish();
    drop(subscription);
    status
}

#[test]
fn a_reading_srt_peer_gets_every_packet() {
    let status = stream_to_listener(usize::MAX, Duration::from_secs(3), quick_retry());
    assert_eq!(status.state, LinkState::Live, "{status:?}");
    assert_eq!(status.dropped_packets, 0, "{status:?}");
    assert!(status.bytes_sent > 0);
}

#[test]
fn a_stalled_srt_peer_backs_up_into_the_priority_drops() {
    // Low thresholds so drops start well before the stalled peer times out on a slow machine.
    let options = LinkOptions {
        thresholds: DropThresholds {
            bframes_ms: 100,
            pframes_ms: 150,
        },
        ..quick_retry()
    };
    let status = stream_to_listener(20, WAIT, options);
    assert!(status.dropped_packets > 0, "{status:?}");
    assert_eq!(status.state, LinkState::Live, "{status:?}");
}

#[test]
fn frames_made_while_the_first_connection_opens_are_not_drops() {
    let options = LinkOptions {
        thresholds: DropThresholds {
            bframes_ms: 100,
            pframes_ms: 150,
        },
        ..quick_retry()
    };
    let port = free_udp_port();
    let pool = EncoderPool::default();
    let wanted = request(Some(video(SIZE.0, SIZE.1, x264(800))), vec![audio(0, 128)]);
    let (subscription, events) = subscribe(&pool, &wanted);
    let mut srt = endpoint(port, "");
    srt.passphrase.clear();
    let targets = vec![LinkTarget {
        endpoint: LinkEndpoint::Srt(srt),
        vod: false,
    }];
    let mut streamer = Streamer::start(subscription.specs(), targets, options);
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) {
        pump(&pool, SIZE, 1, 1);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        thread::sleep(FRAME);
    }
    let status = streamer.statuses().remove(0);
    streamer.finish();
    drop(subscription);
    assert_ne!(status.state, LinkState::Live, "{status:?}");
    assert_eq!(status.dropped_packets, 0, "{status:?}");
}

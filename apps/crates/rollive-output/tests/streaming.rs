mod support;

use std::thread;
use std::time::{Duration, Instant};

use ffmpeg_next::{Dictionary, format, media};
use rollive_output::{
    DelayQueue, EncoderPool, LinkEndpoint, LinkOptions, LinkState, LinkStatus, LinkTarget,
    NalPriority, Reconnect, Streamer, Track, TrackPacket, delay_ms,
};
use rollive_setup::{ReconnectSettings, StreamDelay};
use support::{
    audio, free_tcp_port, packets, pump, quick_retry, request, subscribe, track_packet, video, x264,
};

const SIZE: (u32, u32) = (160, 90);
const WAIT: Duration = Duration::from_secs(20);
/// Seconds a test server waits for its client before giving up, so a broken test never hangs.
const LISTEN_TIMEOUT: &str = "8";

/// A local RTMP server reading up to `packets` packets; returns how many audio streams it saw
/// and how many packets arrived.
fn serve(url: String, packets: usize) -> thread::JoinHandle<(usize, usize)> {
    thread::spawn(move || {
        let mut options = Dictionary::new();
        options.set("listen", "1");
        options.set("timeout", LISTEN_TIMEOUT);
        options.set("rw_timeout", "8000000");
        let Ok(mut input) = format::input_with_dictionary(&url, options) else {
            return (0, 0);
        };
        let audio = input
            .streams()
            .filter(|s| s.parameters().medium() == media::Type::Audio)
            .count();
        (audio, input.packets().take(packets).count())
    })
}

fn packet(track: Track, at_ms: i64) -> TrackPacket {
    track_packet(
        track,
        &[0, 0, 1, 0x65],
        at_ms,
        ffmpeg_next::Rational(1, 1000),
        NalPriority::Highest,
    )
}

#[test]
fn waits_grow_by_the_factor_up_to_fifteen_minutes() {
    let settings = ReconnectSettings::default();
    assert_eq!(delay_ms(settings, 1.5, 1), 2000);
    assert_eq!(delay_ms(settings, 1.5, 2), 3000);
    assert_eq!(delay_ms(settings, 1.5, 3), 4500);
    assert_eq!(delay_ms(settings, 1.5, 4), 6750);
    assert_eq!(delay_ms(settings, 1.55, 2), 3100);
    assert_eq!(delay_ms(settings, 1.5, 40), 15 * 60 * 1000);
    let reconnect = Reconnect::new(settings, 1.0);
    assert!((reconnect.growth() - 1.55).abs() < 1e-9);
    let random = Reconnect::with_random_jitter(settings);
    assert!((1.5..=1.55).contains(&random.growth()));
}

#[test]
fn reconnect_waits_and_fails_when_retries_run_out() {
    let settings = ReconnectSettings {
        enabled: true,
        retry_delay_s: 1,
        max_retries: 2,
    };
    let mut reconnect = Reconnect::new(settings, 0.0);
    assert_eq!(reconnect.state(), LinkState::Connecting);
    assert!(reconnect.should_retry(0));
    reconnect.dropped(5000);
    assert!(reconnect.reconnecting());
    assert_eq!(reconnect.wait_ms(), 1000);
    assert!(!reconnect.should_retry(5999));
    assert!(reconnect.should_retry(6000));
    reconnect.dropped(6000);
    assert_eq!((reconnect.attempt(), reconnect.wait_ms()), (2, 1500));
    reconnect.dropped(7500);
    assert_eq!(reconnect.state(), LinkState::Failed);
    assert!(!reconnect.should_retry(u64::MAX));
    let mut live = Reconnect::new(settings, 0.0);
    live.connected();
    assert_eq!((live.state(), live.attempt()), (LinkState::Live, 0));
    assert!(!live.should_retry(u64::MAX));
    live.give_up();
    assert_eq!(live.state(), LinkState::Failed);
    let mut off = Reconnect::new(
        ReconnectSettings {
            enabled: false,
            ..settings
        },
        0.0,
    );
    off.dropped(0);
    assert_eq!(off.state(), LinkState::Failed);
}

#[test]
fn the_delay_holds_packets_exactly_and_grows_while_reconnecting() {
    let delay = StreamDelay {
        enabled: true,
        seconds: 20,
        preserve: true,
    };
    let mut queue = DelayQueue::new(delay);
    assert!(queue.is_empty() && queue.due_in_ms(0).is_none());
    queue.push(packet(Track::Video, 0), 1000);
    queue.push(packet(Track::Video, 33), 1033);
    assert_eq!(queue.len(), 2);
    assert!(queue.pop(21_000, false).is_none());
    assert_eq!(queue.due_in_ms(21_000), Some(1));
    assert!(queue.pop(21_001, false).is_some());
    assert!(queue.pop(26_000, true).is_none());
    assert_eq!(queue.active_ms(), 24_967);
    assert!(queue.pop(26_001, false).is_some());
    let mut live = DelayQueue::new(StreamDelay {
        preserve: false,
        ..delay
    });
    live.push(packet(Track::Video, 0), 0);
    assert!(live.pop(20_001, true).is_some());
    assert_eq!(live.active_ms(), 20_000);
}

#[test]
fn a_long_outage_stops_growing_the_delay() {
    let mut queue = DelayQueue::new(StreamDelay {
        enabled: true,
        seconds: 20,
        preserve: true,
    });
    queue.push(packet(Track::Video, 0), 0);
    queue.push(packet(Track::Video, 33), 50_000);
    assert!(queue.pop(80_000, true).is_none());
    assert_eq!(queue.active_ms(), 80_000);
    assert!(queue.pop(80_001, true).is_some());
    assert_eq!(queue.active_ms(), 80_000);
    assert_eq!(queue.len(), 1);
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the live link to the local RTMP listener never connects on Windows runners while a \
              dead destination retries; pending a Windows investigation"
)]
fn a_dead_destination_does_not_stop_a_live_one() {
    let port = free_tcp_port();
    let live = format!("rtmp://127.0.0.1:{port}/live/test");
    let server = serve(live.clone(), usize::MAX);
    let dead = format!("rtmp://127.0.0.1:{}/live/test", free_tcp_port());
    let pool = EncoderPool::default();
    let wanted = request(
        Some(video(SIZE.0, SIZE.1, x264(400))),
        vec![audio(0, 128), audio(1, 96)],
    );
    let (subscription, events) = subscribe(&pool, &wanted);
    let targets = vec![
        LinkTarget {
            endpoint: LinkEndpoint::Rtmp(dead),
            vod: false,
        },
        LinkTarget {
            endpoint: LinkEndpoint::Rtmp("ftp://nope".into()),
            vod: false,
        },
    ];
    let mut streamer = Streamer::start(subscription.specs(), targets, quick_retry());
    // The live link joins once the dead ones are already failing, and gives the local server
    // time to listen even on a slow machine.
    for _ in 0..10 {
        pump(&pool, SIZE, 3, 2);
        for packet in packets(&events) {
            streamer.write(packet);
        }
    }
    thread::sleep(Duration::from_millis(300));
    streamer.add(LinkTarget {
        endpoint: LinkEndpoint::Rtmp(live),
        vod: true,
    });
    let start = Instant::now();
    let mut statuses: Vec<LinkStatus> = streamer.statuses();
    while start.elapsed() < WAIT {
        pump(&pool, SIZE, 3, 2);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        statuses = streamer.statuses();
        let live = statuses[2].state == LinkState::Live && statuses[2].bytes_sent > 20_000;
        if live && statuses[0].state == LinkState::Reconnecting {
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert_eq!(statuses[2].state, LinkState::Live, "{statuses:?}");
    assert!(statuses[2].bytes_sent > 0);
    assert!((0.0..=1.0).contains(&statuses[2].congestion));
    assert_eq!(statuses[0].state, LinkState::Reconnecting);
    assert!(statuses[0].attempt >= 1);
    assert_eq!(statuses[1].state, LinkState::Failed);
    assert!(streamer.elapsed_ms() > 0);
    streamer.finish();
    drop(subscription);
    let (audio_streams, received) = server.join().unwrap();
    assert!(received > 0);
    assert_eq!(audio_streams, 2, "program audio plus the VOD track");
}

#[test]
fn links_join_and_leave_a_running_stream() {
    let port = free_tcp_port();
    let late = format!("rtmp://127.0.0.1:{port}/live/late");
    let server = serve(late.clone(), 20);
    thread::sleep(Duration::from_millis(300));
    let pool = EncoderPool::default();
    let wanted = request(Some(video(SIZE.0, SIZE.1, x264(400))), vec![audio(0, 128)]);
    let (subscription, events) = subscribe(&pool, &wanted);
    let failing = LinkTarget {
        endpoint: LinkEndpoint::Rtmp("ftp://nope".into()),
        vod: false,
    };
    let mut streamer = Streamer::start(subscription.specs(), vec![failing], LinkOptions::default());
    for _ in 0..10 {
        pump(&pool, SIZE, 3, 2);
        for packet in packets(&events) {
            streamer.write(packet);
        }
    }
    streamer.add(LinkTarget {
        endpoint: LinkEndpoint::Rtmp(late),
        vod: false,
    });
    streamer.remove(0);
    streamer.remove(5);
    let start = Instant::now();
    while start.elapsed() < WAIT && streamer.statuses()[0].bytes_sent < 5_000 {
        pump(&pool, SIZE, 3, 2);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        thread::sleep(Duration::from_millis(30));
    }
    let statuses = streamer.statuses();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].state, LinkState::Live);
    streamer.finish();
    drop(subscription);
    assert!(server.join().unwrap().1 > 0);
}

mod support;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use rollive_output::{
    EncoderPool, LinkEndpoint, LinkState, LinkStatus, LinkTarget, Streamer, WhipEndpoint,
};
use str0m::change::SdpOffer;
use str0m::format::Codec;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, Input, Output, Rtc, RtcConfig};
use support::{audio, opus, packets, pump, quick_retry, request, subscribe, video, x264};

const SIZE: (u32, u32) = (160, 90);
const WAIT: Duration = Duration::from_secs(15);
const TOKEN: &str = "whip-secret-token";
const DATAGRAM: usize = 2000;
const TICK: Duration = Duration::from_millis(10);
const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const BEARER: &str = "authorization: bearer ";
const CONTENT_LENGTH: &str = "content-length: ";

/// What the mock ingest saw: the bearer token and the media it received per codec.
#[derive(Debug, Default)]
struct Received {
    authorized: AtomicBool,
    h264: AtomicUsize,
    opus: AtomicUsize,
    other: AtomicUsize,
}

/// A WHIP endpoint answering one offer over HTTP and receiving its media with a WebRTC peer.
fn ingest() -> (String, Arc<Received>) {
    let listener = TcpListener::bind(SocketAddr::new(LOCALHOST, 0)).unwrap();
    let url = format!("http://{}/whip", listener.local_addr().unwrap());
    let received = Arc::new(Received::default());
    let shared = Arc::clone(&received);
    thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        stream.set_read_timeout(Some(WAIT)).unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut length = 0;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                break;
            }
            let lower = line.trim().to_ascii_lowercase();
            if lower == format!("{BEARER}{TOKEN}") {
                shared.authorized.store(true, Ordering::Relaxed);
            }
            if let Some(value) = lower.strip_prefix(CONTENT_LENGTH) {
                length = value.parse().unwrap_or(0);
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let offer = SdpOffer::from_sdp_string(&String::from_utf8_lossy(&body)).unwrap();
        let socket = UdpSocket::bind(SocketAddr::new(LOCALHOST, 0)).unwrap();
        let mut rtc = RtcConfig::new().set_ice_lite(true).build(Instant::now());
        rtc.add_local_candidate(Candidate::host(socket.local_addr().unwrap(), "udp").unwrap());
        let answer = rtc.sdp_api().accept_offer(offer).unwrap().to_sdp_string();
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 201 Created\r\nContent-Type: application/sdp\r\nLocation: /whip/1\r\n\
             Content-Length: {}\r\n\r\n{answer}",
            answer.len()
        )
        .unwrap();
        stream.flush().unwrap();
        thread::spawn(move || hang_ups(&listener));
        receive(&mut rtc, &socket, &shared);
    });
    (url, received)
}

/// Acknowledges the session teardown (`DELETE` on the resource) and anything after it.
fn hang_ups(listener: &TcpListener) {
    while let Ok((mut stream, _)) = listener.accept() {
        let _ = stream.set_read_timeout(Some(TICK));
        let _ = stream.read(&mut [0; DATAGRAM]);
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
    }
}

fn receive(rtc: &mut Rtc, socket: &UdpSocket, received: &Received) {
    let start = Instant::now();
    let mut buffer = vec![0; DATAGRAM];
    while rtc.is_alive() && start.elapsed() < WAIT {
        let deadline = match rtc.poll_output() {
            Ok(Output::Timeout(deadline)) => deadline,
            Ok(Output::Transmit(transmit)) => {
                let _ = socket.send_to(&transmit.contents, transmit.destination);
                continue;
            }
            Ok(Output::Event(Event::MediaData(data))) => {
                let counter = match data.params.spec().codec {
                    Codec::H264 => &received.h264,
                    Codec::Opus => &received.opus,
                    _ => &received.other,
                };
                counter.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            Ok(Output::Event(_)) => continue,
            Err(_) => return,
        };
        let wait = deadline.saturating_duration_since(Instant::now()).min(TICK);
        if wait.is_zero() {
            let _ = rtc.handle_input(Input::Timeout(Instant::now()));
            continue;
        }
        socket.set_read_timeout(Some(wait)).unwrap();
        let input = match socket.recv_from(&mut buffer) {
            Ok((size, source)) => {
                let Ok(contents) = buffer[..size].try_into() else {
                    continue;
                };
                Input::Receive(
                    Instant::now(),
                    Receive {
                        proto: Protocol::Udp,
                        source,
                        destination: socket.local_addr().unwrap(),
                        contents,
                    },
                )
            }
            Err(_) => Input::Timeout(Instant::now()),
        };
        let _ = rtc.handle_input(input);
    }
}

/// Distribution builds of libav often leave the WHIP muxer out; probing writes a scratch file.
fn whip_muxer_built() -> bool {
    let probe = std::env::temp_dir().join("rollive-whip-probe");
    let built =
        ffmpeg_next::init().is_ok() && ffmpeg_next::format::output_as(&probe, "whip").is_ok();
    let _ = std::fs::remove_file(probe);
    built
}

#[test]
fn whip_sends_h264_and_opus_with_the_bearer_token() {
    if !whip_muxer_built() {
        return;
    }
    let (url, received) = ingest();
    let pool = EncoderPool::default();
    let wanted = request(
        Some(video(SIZE.0, SIZE.1, x264(400))),
        vec![audio(0, 128), opus(0, 96)],
    );
    let (subscription, events) = subscribe(&pool, &wanted);
    let targets = vec![LinkTarget {
        endpoint: LinkEndpoint::Whip(WhipEndpoint {
            url,
            token: TOKEN.into(),
        }),
        vod: false,
    }];
    let options = quick_retry();
    let mut streamer = Streamer::start(subscription.specs(), targets, options);
    let start = Instant::now();
    let mut status = LinkStatus::default();
    while start.elapsed() < WAIT {
        pump(&pool, SIZE, 3, 1);
        for packet in packets(&events) {
            streamer.write(packet);
        }
        status = streamer.statuses().remove(0);
        if received.h264.load(Ordering::Relaxed) > 20 && received.opus.load(Ordering::Relaxed) > 5 {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    streamer.finish();
    drop(subscription);
    assert_eq!(status.state, LinkState::Live, "{status:?}");
    assert!(received.authorized.load(Ordering::Relaxed));
    assert!(received.h264.load(Ordering::Relaxed) > 20, "{received:?}");
    assert!(received.opus.load(Ordering::Relaxed) > 5, "{received:?}");
    assert_eq!(received.other.load(Ordering::Relaxed), 0);
}

#[test]
fn whip_endpoints_never_print_their_token() {
    let whip = WhipEndpoint {
        url: "https://whip.example.com/live".into(),
        token: TOKEN.into(),
    };
    assert!(!format!("{whip:?}").contains(TOKEN));
    assert!(format!("{whip:?}").contains("whip.example.com"));
}

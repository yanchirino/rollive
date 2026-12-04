use std::thread;
use std::time::Duration;

use ffmpeg_next::{Dictionary, format};
use free_port::free_port;
use rollive_desktop::wizard::{
    ProbeResult, Recommendation, WizardRequest, WizardUsage, apply, endpoint, recommend, run,
    test_url,
};
use rollive_setup::{Destination, Platform, Setup, SetupKind};
use uuid::Uuid;

#[path = "support/free_port.rs"]
mod free_port;

const BASE: (u32, u32) = (1920, 1080);

fn request(usage: WizardUsage, max_height: u32, fps: u32) -> WizardRequest {
    WizardRequest {
        usage,
        max_height,
        fps,
    }
}

fn probe(upload_kbps: u32) -> ProbeResult {
    ProbeResult {
        id: Uuid::new_v4(),
        latency_ms: Some(20),
        upload_kbps,
    }
}

#[test]
fn endpoints_default_their_port_and_skip_udp() {
    let cases = [
        (
            "rtmp://live.twitch.tv/app/key",
            Some(("live.twitch.tv", 1935)),
        ),
        (
            "rtmps://ingest.kick.com:4443/app",
            Some(("ingest.kick.com", 4443)),
        ),
        (
            "https://whip.example.com?x=1",
            Some(("whip.example.com", 443)),
        ),
        ("http://local", Some(("local", 80))),
        ("srt://203.0.113.10:9000", None),
        ("nonsense", None),
        ("rtmp://host:port/app", None),
    ];
    for (url, expected) in cases {
        assert_eq!(
            endpoint(url),
            expected.map(|(h, p)| (h.to_string(), p)),
            "{url}"
        );
    }
}

#[test]
fn recording_only_keeps_the_requested_quality() {
    let rec = recommend(request(WizardUsage::Record, 1080, 60), BASE, true, &[]);
    assert_eq!(
        (rec.output_width, rec.output_height, rec.fps),
        (1920, 1080, 60)
    );
    assert_eq!((rec.stream_kbps, rec.record_kbps), (6000, 12_000));
}

#[test]
fn slow_upload_lowers_resolution_and_fps() {
    let probes = [
        (Platform::Youtube, probe(5000)),
        (Platform::Twitch, probe(50_000)),
    ];
    let rec = recommend(
        request(WizardUsage::Both, 1440, 60),
        (2560, 1440),
        true,
        &probes,
    );
    assert_eq!(
        (rec.output_width, rec.output_height, rec.fps),
        (1280, 720, 30)
    );
    assert_eq!(rec.stream_kbps, 3750);
    assert_eq!(rec.probes.len(), 2);
}

#[test]
fn platform_caps_and_software_encoders_limit_quality() {
    let probes = [(Platform::Twitch, probe(100_000))];
    let rec = recommend(
        request(WizardUsage::Stream, 2160, 60),
        (3840, 2160),
        false,
        &probes,
    );
    assert_eq!(
        (rec.output_height, rec.fps, rec.stream_kbps),
        (1080, 60, 6000)
    );
    assert!(!rec.hardware_encoder);
    let starved = [(Platform::Custom, probe(100))];
    let rec = recommend(request(WizardUsage::Stream, 1080, 60), BASE, true, &starved);
    assert_eq!((rec.output_height, rec.fps, rec.stream_kbps), (480, 30, 75));
    assert_eq!(rec.output_width, 852);
}

#[test]
fn applying_keeps_the_canvas() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let rec = Recommendation {
        output_width: 1280,
        output_height: 720,
        fps: 30,
        stream_kbps: 3000,
        record_kbps: 6000,
        hardware_encoder: true,
        probes: Vec::new(),
    };
    apply(&mut setup, &rec, rollive_setup::EncoderId::X264);
    assert_eq!(
        (setup.video.base_width, setup.video.output_width),
        (1920, 1280)
    );
    assert_eq!(
        (
            setup.video.frame_rate(),
            setup.stream.encoder.bitrate_kbps()
        ),
        (rollive_setup::FrameRate::new(30, 1), Some(3000))
    );
    assert_eq!(setup.recording.encoder.bitrate_kbps(), Some(6000));
}

#[test]
fn run_measures_a_live_destination() {
    let port = free_port();
    let server_url = format!("rtmp://127.0.0.1:{port}/live");
    let listen = format!("{server_url}/key");
    let server = thread::spawn(move || {
        // The latency probe's bare TCP connect takes the first accept and the stream may land on a
        // retry, so keep accepting, each wait bounded, until packets arrive or time runs out.
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        while std::time::Instant::now() < deadline {
            let mut options = Dictionary::new();
            options.set("listen", "1");
            options.set("timeout", "3");
            options.set("rw_timeout", "3000000");
            if let Ok(mut input) = format::input_with_dictionary(&listen, options) {
                let packets = input.packets().count();
                if packets > 0 {
                    return packets;
                }
            }
        }
        0
    });
    thread::sleep(Duration::from_millis(300));
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    setup.video.base_width = 320;
    setup.video.base_height = 180;
    let streamed = [Destination::new(Platform::Custom, "Local", &server_url)];
    let rec = run(
        &setup,
        &streamed,
        request(WizardUsage::Both, 1080, 30),
        |_| "key".into(),
        Duration::from_secs(3),
    )
    .unwrap();
    let probe = rec.probes[0];
    assert_eq!(probe.id, streamed[0].id);
    assert!(probe.latency_ms.is_some());
    assert!(probe.upload_kbps > 0);
    assert!(server.join().unwrap() > 0);
    let offline = run(
        &setup,
        &streamed,
        request(WizardUsage::Record, 720, 30),
        |_| String::new(),
        Duration::ZERO,
    )
    .unwrap();
    assert_eq!(offline.probes.len(), 0);
}

#[test]
fn only_twitch_gets_the_bandwidth_test_flag() {
    assert_eq!(
        test_url(Platform::Twitch, "rtmp://t/app/k"),
        "rtmp://t/app/k?bandwidthtest=true"
    );
    assert_eq!(
        test_url(Platform::Kick, "rtmps://k/app/k"),
        "rtmps://k/app/k"
    );
}

#[test]
fn applying_swaps_a_software_encoder_for_the_hardware_one() {
    use rollive_setup::EncoderId;

    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    setup.stream.encoder = EncoderId::X264.defaults();
    setup.recording.encoder = EncoderId::ProRes.defaults();
    let rec = Recommendation {
        output_width: 1920,
        output_height: 1080,
        fps: 60,
        stream_kbps: 4500,
        record_kbps: 9000,
        hardware_encoder: true,
        probes: Vec::new(),
    };
    apply(&mut setup, &rec, EncoderId::NvencH264);
    assert_eq!(setup.stream.encoder.id(), EncoderId::NvencH264);
    assert_eq!(setup.stream.encoder.bitrate_kbps(), Some(4500));
    assert_eq!(setup.recording.encoder.id(), EncoderId::ProRes);
}

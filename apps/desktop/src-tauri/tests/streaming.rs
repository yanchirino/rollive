use std::thread;
use std::time::{Duration, Instant};

use ffmpeg_next::{Dictionary, format};
use free_port::free_port;
use rollive_desktop::encoding::{recording_request, stream_request};
use rollive_desktop::streaming::link_options;
use rollive_desktop::streaming::{
    StreamOutput, StreamingHandle, Target, stream_outputs, stream_targets,
};
use rollive_media::VideoPlanes;
use rollive_output::{AudioCodec, EncoderPool, KeyedPicture, LinkEndpoint, LinkState, PictureKey};
use rollive_setup::{
    ColorFormat, Destination, OutputCanvas, Platform, Setup, SetupKind, SrtSettings,
    VideoEncoderSettings, X264Preset, X264Settings,
};
use uuid::Uuid;

#[path = "support/free_port.rs"]
mod free_port;

const SIZE: (u32, u32) = (160, 90);

#[test]
fn only_selected_destinations_stream_with_their_keys() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let twitch = Destination::new(Platform::Twitch, "Twitch", "");
    let off = Destination::new(Platform::Custom, "Off", "rtmp://x/app");
    let id = twitch.id;
    setup.destinations = vec![id];
    let streamed = setup.streamed(&[twitch, off]);
    let targets = stream_targets(&setup, &streamed, |_| "key".into());
    let url = "rtmp://live.twitch.tv/app/key".to_string();
    assert_eq!(
        targets,
        [Target {
            id,
            endpoint: LinkEndpoint::Rtmp(url.clone()),
            vod: false
        }]
    );
    setup.stream.vod.enabled = true;
    assert!(stream_targets(&setup, &streamed, |_| "key".into())[0].vod);
    assert_eq!(stream_request(&setup, &streamed).audio.len(), 2);
    let options = link_options(&setup.stream);
    assert_eq!(options.thresholds.bframes_ms, 700);
    assert_eq!(options.reconnect.max_retries, 25);
    assert!(!options.delay.enabled);
}

#[test]
fn srt_and_whip_destinations_carry_their_secret_outside_the_url() {
    let setup = Setup::new("A", SetupKind::Stream, "Escena");
    let mut srt = Destination::new(Platform::Custom, "SRT", "srt://203.0.113.10:9000");
    srt.srt = SrtSettings {
        stream_id: "live/a".into(),
        latency_ms: 1,
    };
    let whip = Destination::new(Platform::Custom, "WHIP", "https://whip.example.com/live");
    let streamed = vec![srt, whip];
    let targets = stream_targets(&setup, &streamed, |_| "secret-0123".into());
    let LinkEndpoint::Srt(srt) = &targets[0].endpoint else {
        panic!("{:?}", targets[0]);
    };
    assert_eq!(srt.url, "srt://203.0.113.10:9000");
    assert_eq!(
        (srt.stream_id.as_str(), srt.passphrase.as_str()),
        ("live/a", "secret-0123")
    );
    assert_eq!(
        srt.latency,
        Duration::from_millis(20),
        "clamped to the SRT minimum"
    );
    let LinkEndpoint::Whip(whip) = &targets[1].endpoint else {
        panic!("{:?}", targets[1]);
    };
    assert_eq!(whip.url, "https://whip.example.com/live");
    assert_eq!(whip.token, "secret-0123");
    let request = stream_request(&setup, &streamed);
    let codecs: Vec<_> = request.audio.iter().map(|a| a.codec).collect();
    assert_eq!(codecs, [AudioCodec::Aac, AudioCodec::Opus]);
    let video = request.video.unwrap();
    assert_eq!(video.encoder, setup.stream.encoder.without_bframes());
    assert!(video.low_latency);
    let srt_only = stream_request(&setup, &streamed[..1]);
    assert_eq!(srt_only.audio.len(), 1);
    let srt_video = srt_only.video.unwrap();
    assert!(srt_video.low_latency);
    assert_eq!(srt_video.encoder, setup.stream.encoder);
    assert!(!stream_request(&setup, &[]).video.unwrap().low_latency);
}

#[test]
fn handle_streams_to_a_server_until_stopped() {
    let port = free_port();
    let url = format!("rtmp://127.0.0.1:{port}/live/k");
    let listen = url.clone();
    let server = thread::spawn(move || {
        let mut options = Dictionary::new();
        options.set("listen", "1");
        options.set("timeout", "8");
        options.set("rw_timeout", "8000000");
        format::input_with_dictionary(&listen, options)
            .map_or(0, |mut input| input.packets().take(10).count())
    });
    thread::sleep(Duration::from_millis(300));
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    setup.video.output_width = SIZE.0;
    setup.video.output_height = SIZE.1;
    setup.stream.encoder = VideoEncoderSettings::X264(X264Settings {
        preset: X264Preset::Ultrafast,
        bitrate_kbps: 500,
        keyint_s: 1,
        ..X264Settings::default()
    });
    setup.stream.dynamic_bitrate = true;
    let pool = EncoderPool::default();
    let handle = StreamingHandle::default();
    assert!(!handle.status().active);
    let id = Uuid::new_v4();
    let target = Target {
        id,
        endpoint: LinkEndpoint::Rtmp(url),
        vod: false,
    };
    let options = link_options(&setup.stream);
    let status = handle
        .start(
            &pool,
            vec![output(&setup, vec![target.clone()])],
            link_options(&setup.stream),
        )
        .unwrap();
    assert!(status.active && status.started_at.is_some() && !status.fallback);
    let start = Instant::now();
    let shapes = ColorFormat::Nv12.planes(SIZE.0, SIZE.1);
    let key = PictureKey {
        canvas: OutputCanvas::Main,
        size: SIZE,
        color: setup.video.color,
    };
    let mut shade = 0_u8;
    while start.elapsed() < Duration::from_secs(10) {
        shade = shade.wrapping_add(9);
        let picture = VideoPlanes {
            width: SIZE.0,
            height: SIZE.1,
            planes: shapes.iter().map(|s| vec![shade; s.len()]).collect(),
        };
        pool.push_video(KeyedPicture::new(key, picture));
        pool.push_audio(&[vec![0.0; 3200]]);
        let links = handle.status().links;
        if links.first().is_some_and(|l| l.link.bytes_sent > 0) {
            break;
        }
        thread::sleep(Duration::from_millis(33));
    }
    let links = handle.status().links;
    assert_eq!((links[0].id, links[0].link.state), (id, LinkState::Live));
    assert!(handle.is_active());
    handle.sync(&pool, &[], options).unwrap();
    wait_until(|| handle.status().links.is_empty());
    handle
        .sync(&pool, &[output(&setup, vec![target])], options)
        .unwrap();
    wait_until(|| handle.status().links.len() == 1);
    let stopped = handle.stop();
    assert!(!stopped.active && stopped.links.is_empty());
    assert!(server.join().unwrap() > 0);
    assert!(!pool.is_active());
}

#[test]
fn a_dynamic_bitrate_stream_asks_for_its_own_encoder() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    assert!(!stream_request(&setup, &[]).video.unwrap().dynamic);
    setup.stream.dynamic_bitrate = true;
    let stream = stream_request(&setup, &[]).video.unwrap();
    let recording = recording_request(&setup).video.unwrap();
    assert!(stream.dynamic && !recording.dynamic);
    assert_eq!(stream.encoder, recording.encoder);
    assert_ne!(stream, recording);
}

#[test]
fn a_bad_request_fails_to_start() {
    let handle = StreamingHandle::default();
    let setup = Setup::new("A", SetupKind::Stream, "Escena");
    let mut request = stream_request(&setup, &[]);
    request.audio[0].channels = 0;
    request.video = None;
    let output = StreamOutput {
        canvas: OutputCanvas::Main,
        request,
        targets: Vec::new(),
    };
    let pool = EncoderPool::default();
    assert!(
        handle
            .start(&pool, vec![output], link_options(&setup.stream))
            .is_err()
    );
    assert!(!handle.is_active());
}

fn wait_until(done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() && start.elapsed() < Duration::from_secs(3) {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(done());
}

fn output(setup: &Setup, targets: Vec<Target>) -> StreamOutput {
    StreamOutput {
        canvas: OutputCanvas::Main,
        request: stream_request(setup, &[]),
        targets,
    }
}

#[test]
fn each_destination_streams_the_canvas_it_was_given() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    let main = Destination::new(Platform::Twitch, "Twitch", "");
    let upright = Destination::new(Platform::Custom, "Reels", "rtmp://x/app");
    setup.vertical_destinations = vec![upright.id];
    let streamed = [main.clone(), upright.clone()];
    let split = |setup: &Setup| -> Vec<_> {
        stream_outputs(setup, &streamed, |_| "key".into())
            .into_iter()
            .map(|o| {
                let video = o.request.video.unwrap();
                let ids: Vec<Uuid> = o.targets.iter().map(|t| t.id).collect();
                (o.canvas, (video.width, video.height), ids)
            })
            .collect()
    };
    let wide = (1920, 1080);
    let both = vec![main.id, upright.id];
    assert_eq!(split(&setup), [(OutputCanvas::Main, wide, both)]);
    setup.scenes.create_vertical(wide, &[]).unwrap();
    assert_eq!(
        split(&setup),
        [
            (OutputCanvas::Main, wide, vec![main.id]),
            (OutputCanvas::Vertical, (1080, 1920), vec![upright.id]),
        ]
    );
}

#[test]
fn a_destination_keeps_its_canvas_until_the_stream_stops() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
    setup.video.output_width = SIZE.0;
    setup.video.output_height = SIZE.1;
    setup.stream.encoder = VideoEncoderSettings::X264(X264Settings {
        preset: X264Preset::Ultrafast,
        ..X264Settings::default()
    });
    let nowhere = |name: &str| {
        let url = format!("rtmp://127.0.0.1:{}/live", free_port());
        Destination::new(Platform::Custom, name, &url)
    };
    let (kept, late) = (nowhere("Kept"), nowhere("Late"));
    setup.vertical_destinations = vec![kept.id, late.id];
    let outputs =
        |setup: &Setup, streamed: &[Destination]| stream_outputs(setup, streamed, |_| "key".into());
    let options = link_options(&setup.stream);
    let pool = EncoderPool::default();
    let handle = StreamingHandle::default();
    let shows = |expected: &[(Uuid, bool)]| {
        wait_until(|| {
            pool.push_audio(&[vec![0.0; 3200]]);
            let links = handle.status().links;
            let formats: Vec<_> = links.iter().map(|l| (l.id, l.vertical)).collect();
            formats == expected
        });
    };
    let all = [kept.clone(), late.clone()];
    handle
        .start(&pool, outputs(&setup, &all[..1]), options)
        .unwrap();
    shows(&[(kept.id, false)]);

    setup.scenes.create_vertical(SIZE, &[]).unwrap();
    handle.sync(&pool, &outputs(&setup, &all), options).unwrap();
    shows(&[(kept.id, false), (late.id, true)]);
    handle
        .sync(&pool, &outputs(&setup, &all[1..]), options)
        .unwrap();
    shows(&[(late.id, true)]);
    setup.vertical_destinations.clear();
    handle.sync(&pool, &outputs(&setup, &all), options).unwrap();
    shows(&[(kept.id, false), (late.id, true)]);
    assert!(handle.streams_vertical());

    handle
        .sync(&pool, &outputs(&setup, &all[..1]), options)
        .unwrap();
    assert!(!handle.streams_vertical());
    assert!(handle.holds_vertical(&[late.id]) && !handle.holds_vertical(&[kept.id]));
    assert_eq!(handle.status().vertical, [late.id]);

    handle.stop();
    assert_eq!(handle.status().vertical, Vec::<Uuid>::new());
    setup.vertical_destinations = vec![kept.id];
    handle
        .start(&pool, outputs(&setup, &all[..1]), options)
        .unwrap();
    shows(&[(kept.id, true)]);
    handle.stop();
}

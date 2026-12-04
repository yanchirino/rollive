use rollive_setup::{Destination, Platform, SrtSettings, StreamProtocol};

#[test]
fn platforms_use_their_ingest_and_append_the_key() {
    let twitch = Destination::new(Platform::Twitch, "Twitch", "ignored");
    assert_eq!(twitch.url("abc"), "rtmp://live.twitch.tv/app/abc");
    assert_ne!(
        twitch.id,
        Destination::new(Platform::Twitch, "Twitch", "").id
    );
}

#[test]
fn custom_destinations_use_their_server() {
    let own = Destination::new(Platform::Custom, "Propio", " rtmp://live.local/app/ ");
    assert_eq!(own.url("k"), "rtmp://live.local/app/k");
    let srt = Destination::new(
        Platform::Custom,
        "SRT",
        "srt://203.0.113.10:9000?latency=200",
    );
    assert_eq!(srt.url("secret"), "srt://203.0.113.10:9000?latency=200");
    assert_eq!(srt.protocol(), StreamProtocol::Srt);
    assert_eq!(srt.srt, SrtSettings::default());
    let whip = Destination::new(Platform::Custom, "WHIP", "https://whip.example.com/live");
    assert_eq!(whip.protocol(), StreamProtocol::Whip);
    assert_eq!(whip.url("token"), "https://whip.example.com/live");
}

#[test]
fn platforms_always_ingest_over_rtmp() {
    let mut youtube = Destination::new(Platform::Youtube, "YouTube", "");
    youtube.protocol = StreamProtocol::Srt;
    assert_eq!(youtube.protocol(), StreamProtocol::Rtmp);
    assert_eq!(youtube.url("k"), "rtmp://a.rtmp.youtube.com/live2/k");
}

#[test]
fn protocol_follows_the_url_scheme() {
    let cases = [
        ("rtmp://live.twitch.tv/app/key", Some(StreamProtocol::Rtmp)),
        (
            "RTMPS://a.rtmp.youtube.com/live2",
            Some(StreamProtocol::Rtmp),
        ),
        (" srt://host:9000", Some(StreamProtocol::Srt)),
        ("http://127.0.0.1:8080/whip", Some(StreamProtocol::Whip)),
        (
            "https://whip.example.com/endpoint",
            Some(StreamProtocol::Whip),
        ),
        ("ftp://nope", None),
    ];
    for (url, protocol) in cases {
        assert_eq!(StreamProtocol::from_url(url), protocol, "{url}");
    }
    assert!(StreamProtocol::Srt.accepts("srt://host:1"));
    assert!(!StreamProtocol::Whip.accepts("srt://host:1"));
    assert_eq!(StreamProtocol::default(), StreamProtocol::Rtmp);
    assert_eq!(
        Destination::new(Platform::Custom, "x", "nope").protocol,
        StreamProtocol::Rtmp
    );
}

#[test]
fn every_platform_but_custom_has_an_ingest() {
    for platform in Platform::with_accounts() {
        assert!(platform.ingest().is_some_and(|url| url.starts_with("rtmp")));
    }
    assert_eq!(Platform::Custom.ingest(), None);
    assert_eq!(Platform::default(), Platform::Custom);
}

#[test]
fn platform_bitrate_caps() {
    assert_eq!(Platform::Twitch.max_kbps(), 6000);
    assert_eq!(Platform::Kick.max_kbps(), 8000);
    assert_eq!(Platform::Youtube.max_kbps(), 9000);
    assert_eq!(Platform::Custom.max_kbps(), 6000);
}

#[test]
fn platform_slugs_match_their_saved_names() {
    for platform in [Platform::Custom]
        .into_iter()
        .chain(Platform::with_accounts())
    {
        assert_eq!(serde_json::to_value(platform).unwrap(), platform.slug());
    }
}

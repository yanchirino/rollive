mod support;

use rollive_broadcast::{Api, BroadcastError, LiveStage, StreamHealth};
use rollive_setup::{Platform, Privacy, Projection, RegionRule, YoutubeLatency, YoutubeOptions};
use support::{DROP, OK, http_server};

const STREAMS: &str = r#"{"items":[
    {"id":"s1","snippet":{},"cdn":{"ingestionInfo":{"streamName":"other"}}},
    {"id":"s2","snippet":{"isDefaultStream":true},"cdn":{"ingestionInfo":{"streamName":"key-2"}}}
]}"#;

#[test]
fn account_uses_the_default_stream() {
    let (base, _server) = http_server(vec![
        (
            OK,
            r#"{"items":[{"id":"UC1","snippet":{"title":"Jane Doe"}}]}"#,
        ),
        (OK, STREAMS),
    ]);
    let account = Api::at(Platform::Youtube, &base, "", "tok")
        .account()
        .unwrap();
    assert_eq!(
        (
            account.name.as_str(),
            account.channel.as_str(),
            account.key.as_str()
        ),
        ("Jane Doe", "UC1", "key-2")
    );
}

#[test]
fn categories_are_filtered_to_assignable_matches() {
    let (base, _server) = http_server(vec![(
        OK,
        r#"{"items":[
            {"id":"22","snippet":{"title":"People & Blogs","assignable":true}},
            {"id":"18","snippet":{"title":"Short Movies","assignable":false}},
            {"id":"20","snippet":{"title":"Gaming","assignable":true}}
        ]}"#,
    )]);
    let found = Api::at(Platform::Youtube, &base, "", "tok")
        .categories("blog")
        .unwrap();
    assert_eq!((found.len(), found[0].id.as_str()), (1, "22"));
}

const BROADCAST: &str = r#"{"items":[{"snippet":{"title":"t","categoryId":"20","description":"d",
    "scheduledStartTime":"2026-01-01T00:00:00Z"}}]}"#;

#[test]
fn start_creates_and_binds_a_broadcast_then_updates_it() {
    let (base, server) = http_server(vec![
        (OK, STREAMS),
        (OK, r#"{"items":[]}"#),
        (OK, r#"{"id":"b1"}"#),
        (OK, "{}"),
        (OK, BROADCAST),
        (OK, "{}"),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    let options = YoutubeOptions {
        region_rule: RegionRule::Allowed,
        regions: vec!["MX".into()],
        ..YoutubeOptions::default()
    };
    assert_eq!(
        api.start("Hola", Some("22"), Privacy::Private, &options)
            .unwrap()
            .as_deref(),
        Some("b1")
    );
    api.update(Some("b1"), "Otro", None).unwrap();
    assert!(matches!(
        api.update(None, "x", None),
        Err(BroadcastError::Missing(_))
    ));
    let seen = server.join().unwrap();
    assert!(seen[1].0.contains("broadcastStatus=upcoming"));
    assert!(seen[2].1.contains(r#""enableAutoStart":true"#));
    assert!(seen[2].1.contains(r#""latencyPreference":"low""#));
    assert!(seen[2].1.contains(r#""enableDvr":true"#));
    assert!(
        seen[2]
            .1
            .contains(r#""regionIntervals":[{"regionCode":"MX"}]"#)
    );
    assert!(seen[2].1.contains(r#""privacyStatus":"private""#));
    assert!(!seen[2].1.contains("enableEmbed"));
    assert_eq!(
        seen[3].0,
        "POST /liveBroadcasts/bind?part=id&id=b1&streamId=s2"
    );
    assert!(seen[2].1.contains(r#""enableMonitorStream":false"#));
    assert!(seen[2].1.contains(r#""categoryId":"22""#));
    assert_eq!(seen[4].0, "GET /liveBroadcasts?part=snippet&id=b1");
    assert_eq!(seen[5].0, "PUT /liveBroadcasts?part=snippet");
    assert_eq!(
        seen[5].1,
        r#"{"id":"b1","snippet":{"categoryId":"20","description":"d","#.to_owned()
            + r#""scheduledStartTime":"2026-01-01T00:00:00Z","title":"Otro"}}"#
    );
    assert_eq!(seen.len(), 6);
}

#[test]
fn a_channel_that_may_not_embed_gets_the_broadcast_without_it() {
    let refused = r#"{"error":{"code":400,"errors":[{"reason":"invalidEmbedSetting"}]}}"#;
    let (base, server) = http_server(vec![
        (OK, STREAMS),
        (OK, r#"{"items":[]}"#),
        (400, refused),
        (OK, r#"{"id":"b1"}"#),
        (OK, "{}"),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    let id = api
        .start("Hola", None, Privacy::Unlisted, &YoutubeOptions::default())
        .unwrap();
    assert_eq!(id.as_deref(), Some("b1"));
    let seen = server.join().unwrap();
    assert!(seen[2].1.contains("enableEmbed"));
    assert!(!seen[3].1.contains("enableEmbed"));
    assert!(seen[4].0.starts_with("POST /liveBroadcasts/bind"));
}

#[test]
fn start_takes_over_a_broadcast_already_waiting_on_the_stream() {
    let (base, server) = http_server(vec![
        (OK, STREAMS),
        (
            OK,
            r#"{"items":[
                {"id":"other","contentDetails":{"boundStreamId":"s1"},
                    "status":{"lifeCycleStatus":"ready"}},
                {"id":"left","contentDetails":{"boundStreamId":"s2"},
                    "status":{"lifeCycleStatus":"testing"}},
                {"id":"studio","contentDetails":{"boundStreamId":"s2"},
                    "status":{"lifeCycleStatus":"ready"}}]}"#,
        ),
        (OK, "{}"),
        (OK, "{}"),
        (OK, BROADCAST),
        (OK, "{}"),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    let options = YoutubeOptions {
        latency: YoutubeLatency::UltraLow,
        projection: Projection::Spherical,
        regions: vec!["ES".into()],
        preview: true,
        delay_seconds: 30,
        ..YoutubeOptions::default()
    };
    let id = api.start("Hola", None, Privacy::Public, &options).unwrap();
    assert_eq!(id.as_deref(), Some("studio"));
    let seen = server.join().unwrap();
    assert_eq!(
        seen[2].0,
        "POST /liveBroadcasts/transition?part=status&broadcastStatus=complete&id=left"
    );
    assert_eq!(
        seen[3].0,
        "PUT /liveBroadcasts?part=status%2CcontentDetails"
    );
    assert!(seen[3].1.contains(r#""latencyPreference":"ultraLow""#));
    assert!(seen[3].1.contains(r#""enableEmbed":true"#));
    assert!(seen[3].1.contains(r#""projection":"360""#));
    assert!(seen[3].1.contains(r#""excludedRegionCodes":["ES"]"#));
    assert!(seen[3].1.contains(r#""enableAutoStart":false"#));
    assert!(seen[3].1.contains(r#""broadcastStreamDelayMs":30000"#));
    assert!(seen[3].1.contains(r#""enableMonitorStream":true"#));
    assert!(seen[3].1.contains(r#""privacyStatus":"public""#));
    assert!(seen[5].1.contains(r#""title":"Hola""#));
    assert!(!seen[5].1.contains("2026-01-01T00:00:00Z"));
    assert!(seen[5].1.contains("scheduledStartTime"));
}

#[test]
fn a_refused_go_live_moves_the_broadcast_to_testing() {
    let ready = r#"{"items":[{"status":{"lifeCycleStatus":"ready"}}]}"#;
    let live = r#"{"items":[{"status":{"lifeCycleStatus":"live"}}]}"#;
    let (base, server) = http_server(vec![
        (OK, ready),
        (403, "{}"),
        (OK, "{}"),
        (OK, ready),
        (OK, "{}"),
        (OK, live),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    assert!(api.go_live("b1").is_err());
    api.go_live("b1").unwrap();
    api.go_live("b1").unwrap();
    let seen = server.join().unwrap();
    let path = "POST /liveBroadcasts/transition?part=status&broadcastStatus=";
    assert_eq!(seen[1].0, format!("{path}live&id=b1"));
    assert_eq!(seen[2].0, format!("{path}testing&id=b1"));
    assert_eq!(seen[4].0, format!("{path}live&id=b1"));
    assert_eq!(seen.len(), 6);
    assert!(matches!(
        Api::at(Platform::Twitch, &base, "", "tok").go_live("b1"),
        Err(BroadcastError::Unsupported)
    ));
}

#[test]
fn ending_closes_only_a_broadcast_that_went_on_air() {
    let live = r#"{"items":[{"status":{"lifeCycleStatus":"live"}}]}"#;
    let ready = r#"{"items":[{"status":{"lifeCycleStatus":"ready"}}]}"#;
    let (base, server) = http_server(vec![(OK, live), (OK, "{}"), (OK, ready)]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    api.end("b1").unwrap();
    api.end("b2").unwrap();
    let seen = server.join().unwrap();
    assert_eq!(
        seen[1].0,
        "POST /liveBroadcasts/transition?part=status&broadcastStatus=complete&id=b1"
    );
    assert_eq!(seen.len(), 3);
    assert!(matches!(
        Api::at(Platform::Twitch, &base, "", "tok").end("b1"),
        Err(BroadcastError::Unsupported)
    ));
}

#[test]
fn a_preview_moves_the_broadcast_to_testing_once() {
    let ready = r#"{"items":[{"status":{"lifeCycleStatus":"ready"}}]}"#;
    let testing = r#"{"items":[{"status":{"lifeCycleStatus":"testing"}}]}"#;
    let (base, server) = http_server(vec![(OK, ready), (OK, "{}"), (OK, testing)]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    api.preview("b1").unwrap();
    api.preview("b1").unwrap();
    let seen = server.join().unwrap();
    assert_eq!(
        seen[1].0,
        "POST /liveBroadcasts/transition?part=status&broadcastStatus=testing&id=b1"
    );
    assert_eq!(seen.len(), 3);
    assert!(matches!(
        Api::at(Platform::Kick, &base, "", "tok").preview("b1"),
        Err(BroadcastError::Unsupported)
    ));
}

#[test]
fn live_reads_stage_viewers_and_the_bound_stream() {
    let broadcast = r#"{"items":[{"status":{"lifeCycleStatus":"testing"},
        "statistics":{"concurrentViewers":"128"},
        "contentDetails":{"boundStreamId":"s1"}}]}"#;
    let stream = r#"{"items":[{"status":{"healthStatus":{"status":"bad",
        "configurationIssues":[{"type":"bitrateLow","severity":"warning",
        "reason":"Bitrate bajo","description":"Sube el bitrate"}]}}}]}"#;
    let hidden = r#"{"items":[{"status":{"lifeCycleStatus":"live"},
        "contentDetails":{"boundStreamId":"s1"}}]}"#;
    let quiet = r#"{"items":[{"status":{"healthStatus":{"status":"noData"}}}]}"#;
    let (base, server) = http_server(vec![
        (OK, broadcast),
        (OK, stream),
        (OK, hidden),
        (OK, quiet),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    let status = api.live(Some("b1")).unwrap();
    assert_eq!(status.stage, LiveStage::Preview);
    assert_eq!(status.viewers, Some(128));
    assert_eq!(status.health, Some(StreamHealth::Bad));
    assert_eq!(status.issues[0].reason, "Bitrate bajo");
    let status = api.live(Some("b1")).unwrap();
    assert_eq!(status.stage, LiveStage::Live);
    assert_eq!(status.viewers, None);
    assert_eq!(status.health, Some(StreamHealth::NoData));
    assert_eq!(status.issues.len(), 0);
    assert_eq!(api.live(None).unwrap().stage, LiveStage::Offline);
    let seen = server.join().unwrap();
    assert_eq!(
        seen[0].0,
        "GET /liveBroadcasts?part=status%2Cstatistics%2CcontentDetails&id=b1"
    );
    assert_eq!(seen[1].0, "GET /liveStreams?part=status&id=s1");
    assert!(matches!(
        Api::at(Platform::Custom, &base, "", "tok").live(None),
        Err(BroadcastError::Unsupported)
    ));
}

#[test]
fn a_dropped_connection_is_tried_once_more() {
    let (base, server) = http_server(vec![
        (DROP, ""),
        (
            OK,
            r#"{"items":[{"id":"22","snippet":{"title":"People","assignable":true}}]}"#,
        ),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    assert_eq!(api.categories("peo").unwrap().len(), 1);
    assert_eq!(server.join().unwrap().len(), 2);
}

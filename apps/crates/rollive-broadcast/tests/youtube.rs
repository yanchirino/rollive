mod support;

use rollive_broadcast::{Api, BroadcastError};
use rollive_setup::{Platform, Privacy};
use support::{OK, http_server};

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

#[test]
fn start_creates_and_binds_a_broadcast_then_updates_it() {
    let (base, server) = http_server(vec![
        (OK, STREAMS),
        (OK, r#"{"id":"b1"}"#),
        (OK, "{}"),
        (OK, "{}"),
        (OK, "{}"),
    ]);
    let api = Api::at(Platform::Youtube, &base, "", "tok");
    assert_eq!(
        api.start("Hola", Some("22"), Privacy::Private)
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
    assert!(seen[1].1.contains(r#""enableAutoStart":true"#));
    assert!(seen[1].1.contains(r#""latencyPreference":"low""#));
    assert!(seen[1].1.contains(r#""privacyStatus":"private""#));
    assert_eq!(
        seen[2].0,
        "POST /liveBroadcasts/bind?part=id&id=b1&streamId=s2"
    );
    assert!(seen[3].1.contains(r#""categoryId":"22""#));
    assert_eq!(seen[4].1, r#"{"id":"b1","snippet":{"title":"Otro"}}"#);
}

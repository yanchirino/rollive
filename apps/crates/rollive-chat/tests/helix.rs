#[path = "../../rollive-broadcast/tests/support/mod.rs"]
mod support;

use rollive_broadcast::BroadcastError;
use rollive_chat::ChatError;
use rollive_chat::twitch::Helix;
use support::{OK, http_server};

#[test]
fn moderates_through_helix() {
    let (api, server) = http_server(vec![
        (
            OK,
            r#"{"data":[{"id":"mod","login":"mod","display_name":"Mod"}]}"#,
        ),
        (
            OK,
            r#"{"data":[{"id":"chan","login":"chan","display_name":"Chan"}]}"#,
        ),
        (OK, "{}"),
        (OK, "{}"),
    ]);
    let helix = Helix::connect(&api, "cid", "tok", "channel").unwrap();
    helix.delete("m1").unwrap();
    helix.timeout("u9", 600).unwrap();
    let seen = server.join().unwrap();
    assert_eq!(seen[0].0, "GET /users");
    assert_eq!(seen[1].0, "GET /users?login=channel");
    assert!(seen[2].0.contains("message_id=m1") && seen[2].0.contains("moderator_id=mod"));
    assert!(seen[3].1.contains(r#""duration":600"#));
}

#[test]
fn unknown_users_are_rejected() {
    let (api, server) = http_server(vec![(OK, r#"{"data":[]}"#)]);
    assert!(matches!(
        Helix::connect(&api, "cid", "tok", "x"),
        Err(ChatError::Api(BroadcastError::Missing(_)))
    ));
    server.join().unwrap();
}

#[test]
fn channel_badges_replace_global_ones() {
    let users = r#"{"data":[{"id":"u","login":"u","display_name":"U"}]}"#;
    let (api, server) = http_server(vec![
        (OK, users),
        (OK, users),
        (
            OK,
            r#"{"data":[{"set_id":"subscriber","versions":[{"id":"0","image_url_2x":"g.png"}]},
            {"set_id":"vip","versions":[{"id":"1","image_url_2x":"v.png"}]}]}"#,
        ),
        (
            OK,
            r#"{"data":[{"set_id":"subscriber","versions":[{"id":"0","image_url_2x":"c.png"}]}]}"#,
        ),
    ]);
    let images = Helix::connect(&api, "cid", "tok", "u")
        .unwrap()
        .badge_images()
        .unwrap();
    assert_eq!(images.get("subscriber", "0").as_deref(), Some("c.png"));
    assert_eq!(images.get("vip", "1").as_deref(), Some("v.png"));
    assert_eq!(images.get("vip", "2"), None);
    let seen = server.join().unwrap();
    assert_eq!(seen[2].0, "GET /chat/badges/global");
    assert_eq!(seen[3].0, "GET /chat/badges?broadcaster_id=u");
}

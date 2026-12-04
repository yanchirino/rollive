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

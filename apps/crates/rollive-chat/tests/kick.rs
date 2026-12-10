#[path = "../../rollive-broadcast/tests/support/mod.rs"]
mod support;

use std::net::TcpListener;
use std::thread;

use rollive_chat::kick::{KickApi, KickChat};
use rollive_chat::{ChatError, ChatKind, ChatUpdate};
use support::{OK, http_server};
use tungstenite::{Message, accept};

fn frame(event: &str, data: &str) -> String {
    serde_json::json!({ "event": event, "data": data }).to_string()
}

#[test]
fn reads_chatroom_events_and_answers_pings() {
    let (site, http) = http_server(vec![(OK, r#"{"chatroom":{"id":42}}"#)]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let pusher = format!("ws://{}", listener.local_addr().unwrap());
    let socket = thread::spawn(move || {
        let mut socket = accept(listener.accept().unwrap().0).unwrap();
        let subscribe = socket.read().unwrap().into_text().unwrap().to_string();
        for text in [
            frame(
                "App\\Events\\ChatMessageEvent",
                r#"{"id":"k1","content":"hola","sender":{"id":7,"username":"ana"}}"#,
            ),
            frame(
                "App\\Events\\MessageDeletedEvent",
                r#"{"message":{"id":"k0"}}"#,
            ),
            frame(
                "App\\Events\\UserBannedEvent",
                r#"{"user":{"username":"troll"}}"#,
            ),
            frame(
                "App\\Events\\SubscriptionEvent",
                r#"{"username":"bob","months":3}"#,
            ),
            frame("App\\Events\\ChatMessageEvent", "not json"),
            r#"{"event":"pusher:ping"}"#.to_string(),
        ] {
            socket.send(Message::text(text)).unwrap();
        }
        socket.send(Message::binary(vec![0])).unwrap();
        let pong = socket.read().unwrap().into_text().unwrap().to_string();
        (subscribe, pong)
    });
    let mut chat = KickChat::connect(&pusher, &site, "chan").unwrap();
    let mut updates = Vec::new();
    for _ in 0..7 {
        updates.extend(chat.read().unwrap());
    }
    assert_eq!(updates.len(), 4);
    assert!(
        matches!(&updates[0], ChatUpdate::Message(m) if m.author_id == "7" && m.text == "hola")
    );
    assert!(matches!(&updates[1], ChatUpdate::Deleted { id, .. } if id == "k0"));
    assert!(matches!(&updates[2], ChatUpdate::Cleared { author, .. } if author == "troll"));
    assert!(matches!(&updates[3], ChatUpdate::Message(m) if m.kind == ChatKind::Event));
    let (subscribe, pong) = socket.join().unwrap();
    assert!(subscribe.contains("chatrooms.42.v2"));
    assert!(pong.contains("pusher:pong"));
    assert_eq!(http.join().unwrap()[0].0, "GET /channels/chan");
}

#[test]
fn a_refused_subscription_is_reported() {
    let (site, _http) = http_server(vec![(OK, r#"{"chatroom":{"id":42}}"#)]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let pusher = format!("ws://{}", listener.local_addr().unwrap());
    let socket = thread::spawn(move || {
        let mut socket = accept(listener.accept().unwrap().0).unwrap();
        socket.read().unwrap();
        let error = r#"{"event":"pusher:error","data":{"code":4001,"message":"App key"}}"#;
        socket.send(Message::text(error)).unwrap();
        socket.read().ok();
    });
    let mut chat = KickChat::connect(&pusher, &site, "chan").unwrap();
    assert!(matches!(chat.read(), Err(ChatError::Rejected(m)) if m.contains("4001")));
    drop(chat);
    socket.join().unwrap();
}

#[test]
fn api_posts_and_moderates_as_the_broadcaster() {
    let (api, server) = http_server(vec![
        (OK, r#"{"data":[{"broadcaster_user_id":99}]}"#),
        (OK, "{}"),
        (OK, "{}"),
        (OK, "{}"),
    ]);
    let kick = KickApi::connect(&api, "tok", "chan").unwrap();
    kick.send("hola").unwrap();
    kick.delete("k1").unwrap();
    kick.timeout("7", 5).unwrap();
    assert!(matches!(
        kick.timeout("not-a-number", 5),
        Err(ChatError::Denied)
    ));
    let seen = server.join().unwrap();
    assert_eq!(seen[0].0, "GET /channels?slug=chan");
    assert!(seen[1].1.contains(r#""broadcaster_user_id":99"#));
    assert_eq!(seen[2].0, "DELETE /chat/k1");
    assert!(seen[3].1.contains(r#""duration":5"#));
}

#[test]
fn unknown_channels_have_no_chat() {
    let (api, server) = http_server(vec![(OK, r#"{"data":[]}"#)]);
    assert!(matches!(
        KickApi::connect(&api, "tok", "x"),
        Err(ChatError::NoLiveChat)
    ));
    server.join().unwrap();
}

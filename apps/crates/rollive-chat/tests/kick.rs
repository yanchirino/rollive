#[path = "../../rollive-broadcast/tests/support/mod.rs"]
mod support;

use std::net::TcpListener;
use std::thread;

use rollive_chat::kick::{KickApi, KickChat};
use rollive_chat::{BadgeRole, ChatError, ChatKind, ChatPart, ChatUpdate};
use support::{OK, http_server};
use tungstenite::{Message, accept};

fn frame(event: &str, data: &str) -> String {
    serde_json::json!({ "event": event, "data": data }).to_string()
}

#[test]
fn reads_chatroom_events_and_answers_pings() {
    let (site, http) = http_server(vec![(OK, r#"{"id":7,"chatroom":{"id":42}}"#)]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let pusher = format!("ws://{}", listener.local_addr().unwrap());
    let socket = thread::spawn(move || {
        let mut socket = accept(listener.accept().unwrap().0).unwrap();
        let subscribe: Vec<String> = (0..3)
            .map(|_| socket.read().unwrap().into_text().unwrap().to_string())
            .collect();
        for text in [
            frame(
                "App\\Events\\ChatMessageEvent",
                r##"{"id":"k1","content":"hola [emote:37226:KEKW] [x]","sender":{"id":7,
                "username":"ana","identity":{"color":"#53FC18",
                "badges":[{"type":"vip","text":"VIP"},{"type":"og","text":"OG"}]}}}"##,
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
            frame(
                "KicksGifted",
                r#"{"message":"toma [emote:1:GG]","sender":{"id":9,"username":"eva"},
                "gift":{"name":"Rage Quit","amount":500}}"#,
            ),
            frame("App\\Events\\PinnedMessageCreatedEvent", "{}"),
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
    for _ in 0..9 {
        updates.extend(chat.read().unwrap());
    }
    assert_eq!(updates.len(), 5);
    let ChatUpdate::Message(first) = &updates[0] else {
        panic!("expected message");
    };
    assert_eq!(first.author_id, "7");
    assert_eq!(
        first.parts,
        [
            ChatPart::text("hola "),
            ChatPart::Emote {
                name: "KEKW".into(),
                url: Some("https://files.kick.com/emotes/37226/fullsize".into()),
            },
            ChatPart::text(" [x]"),
        ]
    );
    assert_eq!(first.color.as_deref(), Some("#53FC18"));
    let roles: Vec<BadgeRole> = first.badges.iter().map(|b| b.role).collect();
    assert_eq!(roles, [BadgeRole::Vip, BadgeRole::Other]);
    assert!(matches!(&updates[1], ChatUpdate::Deleted { id, .. } if id == "k0"));
    assert!(matches!(&updates[2], ChatUpdate::Cleared { author, .. } if author == "troll"));
    assert!(matches!(&updates[3], ChatUpdate::Message(m) if m.kind == ChatKind::Event));
    let ChatUpdate::Message(kicks) = &updates[4] else {
        panic!("expected kicks");
    };
    assert_eq!(
        (kicks.author.as_str(), kicks.amount.as_deref(), kicks.kind),
        ("eva", Some("500 kicks"), ChatKind::Event)
    );
    assert_eq!(kicks.text(), "toma GG");
    let (subscribe, pong) = socket.join().unwrap();
    assert!(subscribe[0].contains("chatrooms.42.v2"));
    assert!(subscribe[1].contains("\"chatroom_42\""));
    assert!(subscribe[2].contains("\"channel_7\""));
    assert!(pong.contains("pusher:pong"));
    assert_eq!(http.join().unwrap()[0].0, "GET /channels/chan");
}

#[test]
fn a_refused_subscription_is_reported() {
    let (site, _http) = http_server(vec![(OK, r#"{"id":7,"chatroom":{"id":42}}"#)]);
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

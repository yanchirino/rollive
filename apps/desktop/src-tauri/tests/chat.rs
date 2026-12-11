#[path = "support/http.rs"]
mod http;
#[path = "../../../crates/rollive-broadcast/tests/support/mod.rs"]
mod replies;

use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use http::http_server;
use rollive_chat::{ChatKind, ChatMessage, ChatPart, ChatReach, ChatUpdate};
use rollive_desktop::chat::{
    ChatActions, ChatHistory, ChatTarget, Endpoints, Readers, chat_targets,
};
use rollive_setup::{Destination, Platform};
use tungstenite::{Message, accept};

fn destination(platform: Platform, channel: &str) -> Destination {
    let mut destination = Destination::new(platform, "D", "");
    destination.channel = channel.into();
    destination
}

fn target(platform: Platform) -> ChatTarget {
    ChatTarget {
        platform,
        channel: "chan".into(),
    }
}

fn endpoints(base: &str) -> Endpoints {
    Endpoints {
        twitch_irc: base.into(),
        helix: base.into(),
        youtube: base.into(),
        kick_pusher: base.into(),
        kick_site: base.into(),
        kick_api: base.into(),
    }
}

/// A websocket server that sends `greeting` to its only client and records what it receives
/// until a line starting with `until` arrives.
fn fake_socket(
    greeting: &'static str,
    until: &'static str,
) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut socket = accept(listener.accept().unwrap().0).unwrap();
        socket.send(Message::text(greeting)).unwrap();
        let mut received = Vec::new();
        while let Ok(Message::Text(text)) = socket.read() {
            received.push(text.to_string());
            if text.starts_with(until) {
                break;
            }
        }
        received
    });
    (url, server)
}

fn no_renew(_: Platform) -> Option<String> {
    None
}

fn readers() -> (Readers, Receiver<ChatUpdate>) {
    let (updates, received) = mpsc::channel();
    (Readers::new(updates), received)
}

/// Updates up to the first message, so a reach update ahead of it is seen too.
fn until_message(received: &Receiver<ChatUpdate>) -> Vec<ChatUpdate> {
    let mut seen = Vec::new();
    while let Ok(update) = received.recv_timeout(Duration::from_secs(5)) {
        let done = matches!(update, ChatUpdate::Message(_));
        seen.push(update);
        if done {
            break;
        }
    }
    seen
}

fn first_update(received: &Receiver<ChatUpdate>) -> Vec<ChatUpdate> {
    received
        .recv_timeout(Duration::from_secs(5))
        .into_iter()
        .chain(received.try_iter())
        .collect()
}

#[test]
fn followed_chats_come_from_streamed_destinations() {
    let streamed = [
        destination(Platform::Twitch, " Chan "),
        destination(Platform::Twitch, ""),
        destination(Platform::Kick, "slug"),
        destination(Platform::Youtube, ""),
        destination(Platform::Custom, "x"),
    ];
    let platforms: Vec<_> = chat_targets(&streamed).iter().map(|t| t.platform).collect();
    assert_eq!(
        platforms,
        [Platform::Twitch, Platform::Kick, Platform::Youtube]
    );
    assert_eq!(chat_targets(&streamed)[0].channel, "chan");
    assert_eq!(
        Endpoints::live().twitch_irc,
        rollive_chat::twitch::TWITCH_IRC
    );
}

#[test]
fn twitch_reader_forwards_messages_until_unfollowed() {
    let (url, server) = fake_socket("@id=1 :ana!a@a PRIVMSG #chan :hola", "JOIN");
    let (mut readers, received) = readers();
    let token_of = |_| String::new();
    let targets = [target(Platform::Twitch)];
    readers.sync(&targets, &endpoints(&url), &token_of, &no_renew);
    readers.sync(&targets, &endpoints(&url), &token_of, &no_renew);
    let updates = first_update(&received);
    assert!(matches!(&updates[..], [ChatUpdate::Message(m)] if m.text() == "hola"));
    readers.sync(&[], &endpoints(&url), &token_of, &no_renew);
    assert_eq!(received.try_iter().count(), 0);
    assert!(server.join().unwrap().contains(&"JOIN #chan".to_string()));
}

#[test]
fn youtube_reader_polls_with_the_account_token() {
    let page = r#"{"pollingIntervalMillis":60000,"items":[{"id":"m","snippet":
        {"type":"textMessageEvent","displayMessage":"hi"},
        "authorDetails":{"channelId":"UC","displayName":"Ana"}}]}"#;
    let (api, server) = http_server(vec![r#"{"items":[{"snippet":{"liveChatId":"L"}}]}"#, page]);
    let (mut readers, received) = readers();
    let token_of = |_| "tok".to_string();
    readers.sync(
        &[target(Platform::Youtube)],
        &endpoints(&api),
        &token_of,
        &no_renew,
    );
    let updates = until_message(&received);
    assert!(matches!(
        &updates[..],
        [ChatUpdate::Reach { reach: ChatReach::Open, .. }, ChatUpdate::Message(m)] if m.author == "Ana"
    ));
    server.join().unwrap();
}

#[test]
fn youtube_reader_renews_an_expired_token() {
    let page = r#"{"pollingIntervalMillis":60000,"items":[{"id":"m","snippet":
        {"type":"textMessageEvent","displayMessage":"hi"},
        "authorDetails":{"channelId":"UC","displayName":"Ana"}}]}"#;
    let live = r#"{"items":[{"snippet":{"liveChatId":"L"}}]}"#;
    let (api, server) =
        replies::http_server(vec![(401, "{}"), (replies::OK, live), (replies::OK, page)]);
    let renewed = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&renewed);
    let renew = move |_| {
        flag.store(true, Ordering::Relaxed);
        Some("fresh".to_string())
    };
    let (mut readers, received) = readers();
    let token_of = |_| "expired".to_string();
    readers.sync(
        &[target(Platform::Youtube)],
        &endpoints(&api),
        &token_of,
        &renew,
    );
    let updates = until_message(&received);
    assert!(matches!(
        &updates[..],
        [ChatUpdate::Reach { reach: ChatReach::Open, .. }, ChatUpdate::Message(m)] if m.author == "Ana"
    ));
    assert!(renewed.load(Ordering::Relaxed));
    server.join().unwrap();
}

#[test]
fn kick_reader_subscribes_to_the_chatroom() {
    let (site, http) = http_server(vec![r#"{"id":7,"chatroom":{"id":5}}"#]);
    let message = r#"{"event":"App\\Events\\ChatMessageEvent","data":"{\"id\":\"k\",\"content\":\"yo\",\"sender\":{\"id\":1,\"username\":\"bo\"}}"}"#;
    let (pusher, socket) = fake_socket(message, r#"{"data":{"auth":"","channel":"channel_"#);
    let (mut readers, received) = readers();
    let mut points = endpoints(&site);
    points.kick_pusher = pusher;
    readers.sync(
        &[target(Platform::Kick)],
        &points,
        &|_| String::new(),
        &no_renew,
    );
    let updates = first_update(&received);
    assert!(matches!(&updates[..], [ChatUpdate::Message(m)] if m.text() == "yo"));
    let subscribed = socket.join().unwrap();
    assert!(subscribed[0].contains("chatrooms.5.v2"));
    assert!(subscribed.iter().any(|s| s.contains("\"chatroom_5\"")));
    http.join().unwrap();
}

#[test]
fn actions_post_and_moderate_on_each_platform() {
    let (irc, server) = fake_socket("", "PRIVMSG");
    let mut actions = ChatActions::default();
    actions
        .send(&endpoints(&irc), &target(Platform::Twitch), "tok", "hola")
        .unwrap();
    let received = server.join().unwrap();
    assert!(received.contains(&"PASS oauth:tok".to_string()));
    assert!(received.contains(&"PRIVMSG #chan :hola".to_string()));

    let broadcasts = r#"{"items":[{"snippet":{"liveChatId":"L"}}]}"#;
    let (api, http) = http_server(vec![broadcasts, "{}", "{}", "{}"]);
    let youtube = target(Platform::Youtube);
    actions
        .send(&endpoints(&api), &youtube, "tok", "hi")
        .unwrap();
    actions
        .delete(&endpoints(&api), &youtube, "tok", "m")
        .unwrap();
    actions
        .timeout(&endpoints(&api), &youtube, "tok", "UC")
        .unwrap();
    assert!(
        http.join().unwrap()[3]
            .1
            .contains(r#""banDurationSeconds":600"#)
    );

    let channels = r#"{"data":[{"broadcaster_user_id":9}]}"#;
    let (api, http) = http_server(vec![channels, "{}", "{}", "{}"]);
    let kick = target(Platform::Kick);
    actions.send(&endpoints(&api), &kick, "tok", "hi").unwrap();
    actions.delete(&endpoints(&api), &kick, "tok", "k").unwrap();
    actions
        .timeout(&endpoints(&api), &kick, "tok", "7")
        .unwrap();
    assert!(http.join().unwrap()[3].1.contains(r#""duration":10"#));

    let custom = target(Platform::Custom);
    let offline = endpoints("ws://127.0.0.1:1");
    assert!(actions.send(&offline, &custom, "", "x").is_ok());
    assert!(actions.delete(&offline, &custom, "", "x").is_ok());
    assert!(actions.timeout(&offline, &custom, "", "x").is_ok());
    let mut fresh = ChatActions::default();
    assert!(
        fresh
            .send(&offline, &target(Platform::Twitch), "t", "x")
            .is_err()
    );
    assert!(
        fresh
            .delete(&offline, &target(Platform::Twitch), "t", "m")
            .is_err()
    );
}

#[test]
fn youtube_bans_are_lifted_by_the_id_they_got() {
    let broadcasts = r#"{"items":[{"snippet":{"liveChatId":"L"}}]}"#;
    let (api, http) = http_server(vec![broadcasts, r#"{"id":"ban-1"}"#, "{}"]);
    let youtube = target(Platform::Youtube);
    let mut actions = ChatActions::default();
    actions
        .ban(&endpoints(&api), &youtube, "tok", "UC")
        .unwrap();
    actions
        .unban(&endpoints(&api), &youtube, "tok", "UC")
        .unwrap();
    let seen = http.join().unwrap();
    assert!(seen[1].1.contains(r#""type":"permanent""#));
    assert_eq!(seen[2].0, "DELETE /liveChat/bans?id=ban-1");
    assert!(
        actions
            .unban(&endpoints(&api), &youtube, "tok", "UC")
            .is_err()
    );
    let offline = endpoints("ws://127.0.0.1:1");
    assert!(
        actions
            .ban(&offline, &target(Platform::Twitch), "tok", "x")
            .is_err()
    );
}

fn line(id: &str, author: &str) -> ChatUpdate {
    ChatUpdate::Message(ChatMessage {
        id: id.into(),
        platform: Platform::Youtube,
        author: author.into(),
        author_id: format!("{author}-id"),
        parts: vec![ChatPart::text("hola")],
        color: None,
        badges: Vec::new(),
        amount: None,
        kind: ChatKind::Message,
    })
}

#[test]
fn history_follows_what_the_panel_shows() {
    let mut history = ChatHistory::default();
    for update in [
        line("1", "ana"),
        line("2", "luis"),
        line("3", "ana"),
        line("2", "luis"),
    ] {
        history.apply(&update);
    }
    assert_eq!(history.messages().len(), 3);
    assert_eq!(history.by_author(Platform::Youtube, "ana-id").len(), 2);
    history.apply(&ChatUpdate::Deleted {
        platform: Platform::Youtube,
        id: "2".into(),
    });
    history.apply(&ChatUpdate::Cleared {
        platform: Platform::Youtube,
        author: "ana".into(),
    });
    history.apply(&ChatUpdate::MembersOnly {
        platform: Platform::Youtube,
        on: true,
    });
    assert_eq!(history.messages(), Vec::new());
    for n in 0..600 {
        history.apply(&line(&n.to_string(), "ana"));
    }
    assert_eq!(history.messages().len(), 500);
    assert_eq!(history.messages()[0].id, "100");
}

#[test]
fn youtube_chat_stays_closed_until_its_reader_opens_it() {
    let mut history = ChatHistory::default();
    assert_eq!(history.reach(Platform::Youtube), ChatReach::NotLive);
    assert_eq!(history.reach(Platform::Twitch), ChatReach::Open);
    history.apply(&ChatUpdate::Reach {
        platform: Platform::Youtube,
        reach: ChatReach::Open,
    });
    history.apply(&ChatUpdate::Reach {
        platform: Platform::Kick,
        reach: ChatReach::Expired,
    });
    assert_eq!(history.reach(Platform::Youtube), ChatReach::Open);
    assert_eq!(history.reach(Platform::Kick), ChatReach::Expired);
}

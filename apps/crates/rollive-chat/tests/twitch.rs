use std::net::TcpListener;
use std::thread;

use rollive_chat::twitch::{BadgeImages, IrcLine, TwitchChat, to_update};
use rollive_chat::{Badge, BadgeRole, ChatKind, ChatMessage, ChatPart, ChatUpdate};
use rollive_setup::Platform;
use tungstenite::{Message, accept};

#[test]
fn parses_tags_prefix_and_trailing() {
    let line = IrcLine::parse(
        "@display-name=Ana;color=#FF0000;system-msg=sub\\sx3 :ana!ana@ana.tmi PRIVMSG #ch :hola mundo\r\n",
    )
    .unwrap();
    assert_eq!(line.command, "PRIVMSG");
    assert_eq!(line.params, ["#ch"]);
    assert_eq!(line.trailing, "hola mundo");
    assert_eq!(line.nick(), "ana");
    assert_eq!(line.tag("system-msg"), Some("sub x3"));
    assert_eq!(line.tag("missing"), None);
    let ping = IrcLine::parse("PING :tmi.twitch.tv").unwrap();
    assert_eq!(
        (ping.command.as_str(), ping.trailing.as_str()),
        ("PING", "tmi.twitch.tv")
    );
    let escapes = IrcLine::parse("@a=x\\:y\\r\\n\\\\z\\ PING").unwrap();
    assert_eq!(escapes.tag("a"), Some("x;y\r\n\\z"));
    assert_eq!(IrcLine::parse(""), None);
    assert_eq!(IrcLine::parse("@only-tags"), None);
}

#[test]
fn maps_twitch_lines_to_updates() {
    let update = |raw: &str| to_update(&IrcLine::parse(raw).unwrap(), &BadgeImages::default());
    assert_eq!(
        update("@id=1;user-id=5;display-name=Ana :ana!a@a PRIVMSG #c :hi"),
        Some(ChatUpdate::Message(ChatMessage {
            id: "1".into(),
            platform: Platform::Twitch,
            author: "Ana".into(),
            author_id: "5".into(),
            parts: vec![ChatPart::text("hi")],
            color: None,
            badges: Vec::new(),
            amount: None,
            kind: ChatKind::Message,
        }))
    );
    let Some(ChatUpdate::Message(event)) =
        update("@id=2;login=bob;system-msg=bob\\ssubscribed :tmi USERNOTICE #c")
    else {
        panic!("expected event");
    };
    assert_eq!(
        (event.author.as_str(), event.text().as_str()),
        ("bob", "bob subscribed")
    );
    assert_eq!(event.kind, ChatKind::Event);
    let Some(ChatUpdate::Message(plain)) = update(":carl!c@c PRIVMSG #c :yo") else {
        panic!("expected message");
    };
    assert_eq!(plain.author, "carl");
    assert_eq!(
        update("@target-msg-id=9 :tmi CLEARMSG #c :bad"),
        Some(ChatUpdate::Deleted {
            platform: Platform::Twitch,
            id: "9".into()
        })
    );
    assert_eq!(
        update(":tmi CLEARCHAT #c :troll"),
        Some(ChatUpdate::Cleared {
            platform: Platform::Twitch,
            author: "troll".into()
        })
    );
    assert_eq!(update(":tmi CLEARCHAT #c"), None);
    assert_eq!(update(":tmi CLEARMSG #c :x"), None);
    assert_eq!(update(":tmi 001 me :Welcome"), None);
}

#[test]
fn client_joins_reads_answers_pings_and_sends() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut socket = accept(stream).unwrap();
        let mut received = Vec::new();
        for _ in 0..4 {
            received.push(socket.read().unwrap().into_text().unwrap().to_string());
        }
        socket.send(Message::binary(vec![1])).unwrap();
        socket
            .send(Message::text(
                "PING :tmi\r\n@id=7 :ana!a@a PRIVMSG #chan :hola\r\n",
            ))
            .unwrap();
        received.push(socket.read().unwrap().into_text().unwrap().to_string());
        received.push(socket.read().unwrap().into_text().unwrap().to_string());
        received
    });
    let mut chat = TwitchChat::connect(&url, "#Chan", Some(("me", "tok"))).unwrap();
    assert_eq!(chat.read().unwrap(), []);
    let updates = chat.read().unwrap();
    assert!(matches!(&updates[..], [ChatUpdate::Message(m)] if m.text() == "hola"));
    chat.send("line\none").unwrap();
    let received = server.join().unwrap();
    assert!(received[0].starts_with("CAP REQ"));
    assert_eq!(received[1], "PASS oauth:tok");
    assert_eq!(received[2], "NICK me");
    assert_eq!(received[3], "JOIN #chan");
    assert_eq!(received[4], "PONG :tmi");
    assert_eq!(received[5], "PRIVMSG #chan :line one");
}

#[test]
fn anonymous_clients_use_a_justinfan_nick() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut socket = accept(listener.accept().unwrap().0).unwrap();
        socket.read().unwrap();
        socket.read().unwrap().into_text().unwrap().to_string()
    });
    TwitchChat::connect(&url, "c", None).unwrap();
    assert!(server.join().unwrap().starts_with("NICK justinfan"));
}

#[test]
fn emotes_colors_badges_and_bits_come_from_tags() {
    let images = BadgeImages::from_sets(
        serde_json::from_str::<Vec<_>>(
            r#"[{"set_id":"subscriber","versions":[{"id":"12","image_url_2x":"sub.png"}]}]"#,
        )
        .unwrap(),
    );
    let line = IrcLine::parse(
        "@id=3;color=#B48CFF;badges=subscriber/12,moderator/1;emotes=25:7-11/1902:0-4,13-17;\
         bits=500 :n!n@n PRIVMSG #c :Keepoñ Kappa Keepo",
    )
    .unwrap();
    let Some(ChatUpdate::Message(m)) = to_update(&line, &images) else {
        panic!("expected message");
    };
    let emote = |name: &str, id: &str| ChatPart::Emote {
        name: name.into(),
        url: Some(format!(
            "https://static-cdn.jtvnw.net/emoticons/v2/{id}/default/dark/1.0"
        )),
    };
    assert_eq!(
        m.parts,
        [
            emote("Keepo", "1902"),
            ChatPart::text("ñ "),
            emote("Kappa", "25"),
            ChatPart::text(" "),
            emote("Keepo", "1902"),
        ]
    );
    assert_eq!(m.color.as_deref(), Some("#B48CFF"));
    assert_eq!(
        m.badges,
        [
            Badge {
                role: BadgeRole::Member,
                label: "subscriber".into(),
                image: Some("sub.png".into()),
            },
            Badge {
                role: BadgeRole::Moderator,
                label: "moderator".into(),
                image: None,
            },
        ]
    );
    assert_eq!(
        (m.amount.as_deref(), m.kind),
        (Some("500 bits"), ChatKind::Event)
    );
    assert_eq!(m.text(), "Keepoñ Kappa Keepo");
}

#[test]
fn malformed_emote_ranges_are_left_as_text() {
    let line = IrcLine::parse("@emotes=25:3-90,x-1,0-0/bad :n!n@n PRIVMSG #c :hey").unwrap();
    let Some(ChatUpdate::Message(m)) = to_update(&line, &BadgeImages::default()) else {
        panic!("expected message");
    };
    assert_eq!(m.parts.len(), 2);
    assert_eq!(m.text(), "hey");
}

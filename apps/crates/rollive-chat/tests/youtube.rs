#[path = "../../rollive-broadcast/tests/support/mod.rs"]
mod support;

use rollive_chat::youtube::YoutubeChat;
use rollive_chat::{Badge, BadgeRole, ChatError, ChatKind, ChatPart, ChatUpdate};
use support::{OK, http_server};

const BROADCASTS: &str = r#"{"items":[{"snippet":{}},{"snippet":{"liveChatId":"LC"}}]}"#;
/// `streamList` sends one JSON array whose pages arrive as YouTube produces them.
const STREAM: &str = r#"[{"nextPageToken":"P2","items":[
  {"id":"m1","snippet":{"type":"textMessageEvent","displayMessage":"hola"},
   "authorDetails":{"channelId":"UC1","displayName":"Ana"}},
  {"id":"m2","snippet":{"type":"superChatEvent","displayMessage":"$5"},
   "authorDetails":{"channelId":"UC2","displayName":"Bob"}},
  {"id":"m3","snippet":{"type":"messageDeletedEvent",
   "messageDeletedDetails":{"deletedMessageId":"m0"}}},
  {"id":"m4","snippet":{"type":"userBannedEvent",
   "userBannedDetails":{"bannedUserDetails":{"channelId":"UC9","displayName":"Troll"}}}},
  {"id":"m5","snippet":{"type":"pollEvent"}},
  {"id":"m6","snippet":{"type":"textMessageEvent","displayMessage":"orphan"}}
]}
,
{"nextPageToken":"P3","items":[]}
]"#;
const ENDED: &str = r#"{"error":{"errors":[{"reason":"liveChatEnded"}]}}"#;

#[test]
fn streams_pages_and_maps_events() {
    let (api, server) = http_server(vec![
        (OK, BROADCASTS),
        (OK, STREAM),
        (403, ENDED),
        (OK, "{}"),
        (OK, "{}"),
        (OK, "{}"),
    ]);
    let mut chat = YoutubeChat::connect(&api, "tok").unwrap();
    let updates = chat.read().unwrap();
    assert_eq!(updates.len(), 4);
    let ChatUpdate::Message(first) = &updates[0] else {
        panic!()
    };
    assert_eq!(
        (first.author.as_str(), first.author_id.as_str()),
        ("Ana", "UC1")
    );
    assert!(matches!(&updates[1], ChatUpdate::Message(m) if m.kind == ChatKind::Event));
    assert!(matches!(&updates[2], ChatUpdate::Deleted { id, .. } if id == "m0"));
    assert!(matches!(&updates[3], ChatUpdate::Cleared { author, .. } if author == "Troll"));
    assert_eq!(chat.read().unwrap().len(), 0);
    assert_eq!(chat.read().unwrap().len(), 0);
    assert!(matches!(chat.read(), Err(ChatError::Ended)));
    chat.send("hi").unwrap();
    chat.delete("m1").unwrap();
    chat.timeout("UC1", 300).unwrap();
    let seen = server.join().unwrap();
    // The API accepts exactly one filter; `mine` next to `broadcastStatus` is rejected.
    assert!(seen[0].0.contains("broadcastStatus=active") && !seen[0].0.contains("mine"));
    assert!(
        seen[1]
            .0
            .starts_with("GET /liveChat/messages/stream?liveChatId=LC")
    );
    assert!(seen[2].0.contains("pageToken=P3"));
    assert!(seen[3].1.contains(r#""messageText":"hi""#));
    assert_eq!(seen[4].0, "DELETE /liveChat/messages?id=m1");
    assert!(seen[5].1.contains(r#""banDurationSeconds":300"#));
}

#[test]
fn a_refused_stream_falls_back_to_polling() {
    let (api, server) = http_server(vec![
        (OK, BROADCASTS),
        (404, "{}"),
        (
            OK,
            r#"{"nextPageToken":"P2","pollingIntervalMillis":5000,"items":[
              {"id":"m1","snippet":{"type":"textMessageEvent","displayMessage":"hola"},
               "authorDetails":{"channelId":"UC1","displayName":"Ana"}}]}"#,
        ),
    ]);
    let mut chat = YoutubeChat::connect(&api, "tok").unwrap();
    assert_eq!(chat.read().unwrap().len(), 1);
    let seen = server.join().unwrap();
    assert!(
        seen[2]
            .0
            .starts_with("GET /liveChat/messages?liveChatId=LC")
    );
}

#[test]
fn without_a_live_broadcast_there_is_no_chat() {
    let (api, server) = http_server(vec![(OK, r#"{"items":[]}"#)]);
    assert!(matches!(
        YoutubeChat::connect(&api, "tok"),
        Err(ChatError::NoLiveChat)
    ));
    server.join().unwrap();
}

const EVENTS: &str = r#"[{"items":[
  {"id":"s1","snippet":{"type":"superStickerEvent",
   "superStickerDetails":{"amountDisplayString":"5,00 €",
   "superStickerMetadata":{"altText":"Gato bailando"}}},
   "authorDetails":{"channelId":"UC1","displayName":"Ana"}},
  {"id":"g1","snippet":{"type":"giftEvent","giftDetails":{"giftName":"Corazón","comboCount":3}},
   "authorDetails":{"channelId":"UC2","displayName":"Bob"}},
  {"id":"p1","snippet":{"type":"pollEvent","pollDetails":{"status":"active",
   "metadata":{"questionText":"¿Juego?","options":[{"optionText":"A"},{"optionText":"B"}]}}},
   "authorDetails":{"channelId":"UC0","displayName":"Yo"}},
  {"id":"p1","snippet":{"type":"pollEvent","pollDetails":{"status":"closed",
   "metadata":{"questionText":"¿Juego?","options":[{"optionText":"A","tally":"5"},
   {"optionText":"B","tally":"3"}]}}},
   "authorDetails":{"channelId":"UC0","displayName":"Yo"}},
  {"id":"m9","snippet":{"type":"tombstone"}},
  {"id":"o1","snippet":{"type":"sponsorOnlyModeStartedEvent","displayMessage":"Solo miembros"}},
  {"id":"o2","snippet":{"type":"sponsorOnlyModeEndedEvent","displayMessage":"Todos"}}
]}]"#;

#[test]
fn events_tombstones_and_members_only_mode_are_mapped() {
    let (api, server) = http_server(vec![(OK, BROADCASTS), (OK, EVENTS)]);
    let mut chat = YoutubeChat::connect(&api, "tok").unwrap();
    let updates = chat.read().unwrap();
    let texts: Vec<(String, Option<&str>)> = updates
        .iter()
        .filter_map(|u| match u {
            ChatUpdate::Message(m) if m.kind == ChatKind::Event => {
                Some((m.text(), m.amount.as_deref()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        [
            ("Gato bailando".to_string(), Some("5,00 €")),
            ("Corazón × 3".to_string(), None),
            ("¿Juego? · A 5 · B 3".to_string(), None),
        ]
    );
    assert!(matches!(&updates[3], ChatUpdate::Deleted { id, .. } if id == "m9"));
    assert!(matches!(
        updates[4],
        ChatUpdate::MembersOnly { on: true, .. }
    ));
    assert!(matches!(
        updates[5],
        ChatUpdate::MembersOnly { on: false, .. }
    ));
    assert_eq!(updates.len(), 6);
    server.join().unwrap();
}

#[test]
fn a_permanent_ban_returns_the_id_that_lifts_it() {
    let (api, server) = http_server(vec![(OK, BROADCASTS), (OK, r#"{"id":"B1"}"#), (OK, "{}")]);
    let chat = YoutubeChat::connect(&api, "tok").unwrap();
    let ban = chat.ban("UC9").unwrap();
    chat.unban(&ban).unwrap();
    let seen = server.join().unwrap();
    assert!(seen[1].1.contains(r#""type":"permanent""#));
    assert!(seen[1].1.contains(r#""channelId":"UC9""#));
    assert!(!seen[1].1.contains("banDurationSeconds"));
    assert_eq!(seen[2].0, "DELETE /liveChat/bans?id=B1");
}

const RICH: &str = r#"[{"items":[
  {"id":"r1","snippet":{"type":"textMessageEvent",
   "displayMessage":"hola :face-blue-smiling: a las 10:30: ok :_miembro:"},
   "authorDetails":{"channelId":"UC1","displayName":"Mod","isChatModerator":true,
   "isChatSponsor":true}},
  {"id":"r2","snippet":{"type":"superChatEvent","displayMessage":"5,00 € de Bob",
   "superChatDetails":{"amountDisplayString":"5,00 €","userComment":"¡Sigue así!"}},
   "authorDetails":{"channelId":"UC2","displayName":"Bob","isChatOwner":true}}
]}]"#;

#[test]
fn shortcodes_badges_and_super_chats_are_read() {
    let (api, server) = http_server(vec![(OK, BROADCASTS), (OK, RICH)]);
    let mut chat = YoutubeChat::connect(&api, "tok").unwrap();
    let updates = chat.read().unwrap();
    let [ChatUpdate::Message(text), ChatUpdate::Message(paid)] = &updates[..] else {
        panic!("expected two messages");
    };
    let emoji = |name: &str| ChatPart::Emote {
        name: name.into(),
        url: None,
    };
    assert_eq!(
        text.parts,
        [
            ChatPart::text("hola "),
            emoji("face blue smiling"),
            ChatPart::text(" a las 10:30: ok "),
            emoji("miembro"),
        ]
    );
    let roles: Vec<BadgeRole> = text.badges.iter().map(|b| b.role).collect();
    assert_eq!(roles, [BadgeRole::Moderator, BadgeRole::Member]);
    assert_eq!(text.color, None);
    assert_eq!(paid.text(), "¡Sigue así!");
    assert_eq!(paid.amount.as_deref(), Some("5,00 €"));
    assert_eq!(
        paid.badges,
        [Badge {
            role: BadgeRole::Owner,
            label: "owner".into(),
            image: None,
        }]
    );
    server.join().unwrap();
}

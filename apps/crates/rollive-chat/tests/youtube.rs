#[path = "../../rollive-broadcast/tests/support/mod.rs"]
mod support;

use rollive_chat::youtube::YoutubeChat;
use rollive_chat::{ChatError, ChatKind, ChatUpdate};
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

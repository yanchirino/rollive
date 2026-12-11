use rollive_setup::Platform;

use super::badge_images::BadgeImages;
use super::badges;
use super::emotes;
use super::irc_line::IrcLine;
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_part::ChatPart;
use crate::chat_update::ChatUpdate;

const PRIVMSG: &str = "PRIVMSG";
const USERNOTICE: &str = "USERNOTICE";
const CLEARMSG: &str = "CLEARMSG";
const CLEARCHAT: &str = "CLEARCHAT";

/// What a Twitch IRC line means for the chat panel, if anything.
pub fn to_update(line: &IrcLine, images: &BadgeImages) -> Option<ChatUpdate> {
    let platform = Platform::Twitch;
    match line.command.as_str() {
        PRIVMSG => {
            let bits = line.tag("bits");
            Some(ChatUpdate::Message(ChatMessage {
                parts: emotes::parts(&line.trailing, line.tag("emotes")),
                amount: bits.map(|bits| format!("{bits} bits")),
                kind: if bits.is_some() {
                    ChatKind::Event
                } else {
                    ChatKind::Message
                },
                ..message(line, images)
            }))
        }
        USERNOTICE => Some(ChatUpdate::Message(ChatMessage {
            parts: vec![ChatPart::text(
                line.tag("system-msg").unwrap_or(&line.trailing),
            )],
            kind: ChatKind::Event,
            ..message(line, images)
        })),
        CLEARMSG => Some(ChatUpdate::Deleted {
            platform,
            id: line.tag("target-msg-id")?.to_string(),
        }),
        CLEARCHAT if !line.trailing.is_empty() => Some(ChatUpdate::Cleared {
            platform,
            author: line.trailing.clone(),
        }),
        _ => None,
    }
}

fn message(line: &IrcLine, images: &BadgeImages) -> ChatMessage {
    ChatMessage {
        id: line.tag("id").unwrap_or_default().to_string(),
        platform: Platform::Twitch,
        author: author(line),
        author_id: line.tag("user-id").unwrap_or_default().to_string(),
        parts: Vec::new(),
        color: line.tag("color").map(str::to_string),
        badges: badges::pairs(line.tag("badges"))
            .into_iter()
            .map(|(set, version)| badges::badge(set, images.get(set, version)))
            .collect(),
        amount: None,
        kind: ChatKind::Message,
    }
}

fn author(line: &IrcLine) -> String {
    line.tag("display-name")
        .or_else(|| line.tag("login"))
        .unwrap_or_else(|| line.nick())
        .to_string()
}

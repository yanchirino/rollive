use rollive_setup::Platform;

use super::irc_line::IrcLine;
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_update::ChatUpdate;

const PRIVMSG: &str = "PRIVMSG";
const USERNOTICE: &str = "USERNOTICE";
const CLEARMSG: &str = "CLEARMSG";
const CLEARCHAT: &str = "CLEARCHAT";

/// What a Twitch IRC line means for the chat panel, if anything.
pub fn to_update(line: &IrcLine) -> Option<ChatUpdate> {
    let platform = Platform::Twitch;
    match line.command.as_str() {
        PRIVMSG => Some(ChatUpdate::Message(ChatMessage {
            id: line.tag("id").unwrap_or_default().to_string(),
            platform,
            author: author(line),
            author_id: line.tag("user-id").unwrap_or_default().to_string(),
            text: line.trailing.clone(),
            kind: ChatKind::Message,
        })),
        USERNOTICE => Some(ChatUpdate::Message(ChatMessage {
            id: line.tag("id").unwrap_or_default().to_string(),
            platform,
            author: author(line),
            author_id: line.tag("user-id").unwrap_or_default().to_string(),
            text: line.tag("system-msg").unwrap_or(&line.trailing).to_string(),
            kind: ChatKind::Event,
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

fn author(line: &IrcLine) -> String {
    line.tag("display-name")
        .or_else(|| line.tag("login"))
        .unwrap_or_else(|| line.nick())
        .to_string()
}

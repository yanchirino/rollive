use rollive_setup::Platform;

use super::payload::Item;
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_update::ChatUpdate;

const TEXT: &str = "textMessageEvent";
const DELETED: &str = "messageDeletedEvent";
const BANNED: &str = "userBannedEvent";
const EVENTS: [&str; 4] = [
    "superChatEvent",
    "newSponsorEvent",
    "memberMilestoneChatEvent",
    "membershipGiftingEvent",
];

pub fn to_update(item: Item) -> Option<ChatUpdate> {
    let platform = Platform::Youtube;
    let kind = item.snippet.kind.as_str();
    if kind == DELETED {
        let id = item.snippet.message_deleted_details?.deleted_message_id;
        return Some(ChatUpdate::Deleted { platform, id });
    }
    if kind == BANNED {
        let author = item
            .snippet
            .user_banned_details?
            .banned_user_details
            .display_name;
        return Some(ChatUpdate::Cleared { platform, author });
    }
    let kind = if kind == TEXT {
        ChatKind::Message
    } else if EVENTS.contains(&kind) {
        ChatKind::Event
    } else {
        return None;
    };
    let author = item.author_details?;
    Some(ChatUpdate::Message(ChatMessage {
        id: item.id,
        platform,
        author: author.display_name,
        author_id: author.channel_id,
        text: item.snippet.display_message,
        kind,
    }))
}

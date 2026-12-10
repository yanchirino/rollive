use rollive_setup::Platform;

use super::payload::{BannedData, ChatMessageData, DeletedData, Frame, SubscriptionData};
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_update::ChatUpdate;

const MESSAGE: &str = "App\\Events\\ChatMessageEvent";
const DELETED: &str = "App\\Events\\MessageDeletedEvent";
const BANNED: &str = "App\\Events\\UserBannedEvent";
const SUBSCRIPTION: &str = "App\\Events\\SubscriptionEvent";

/// What a Kick Pusher frame means for the chat panel, if anything.
pub fn to_update(frame: &Frame) -> Option<ChatUpdate> {
    let platform = Platform::Kick;
    match frame.event.as_str() {
        MESSAGE => {
            let data: ChatMessageData = serde_json::from_str(frame.text()).ok()?;
            Some(ChatUpdate::Message(ChatMessage {
                id: data.id,
                platform,
                author: data.sender.username,
                author_id: data.sender.id.to_string(),
                text: data.content,
                kind: ChatKind::Message,
            }))
        }
        DELETED => {
            let data: DeletedData = serde_json::from_str(frame.text()).ok()?;
            Some(ChatUpdate::Deleted {
                platform,
                id: data.message.id,
            })
        }
        BANNED => {
            let data: BannedData = serde_json::from_str(frame.text()).ok()?;
            Some(ChatUpdate::Cleared {
                platform,
                author: data.user.username,
            })
        }
        SUBSCRIPTION => {
            let data: SubscriptionData = serde_json::from_str(frame.text()).ok()?;
            Some(ChatUpdate::Message(ChatMessage {
                id: format!("sub-{}-{}", data.username, data.months),
                platform,
                author: data.username,
                author_id: String::new(),
                text: data.months.to_string(),
                kind: ChatKind::Event,
            }))
        }
        _ => None,
    }
}

use rollive_setup::Platform;

use super::badges;
use super::emotes;
use std::hash::{DefaultHasher, Hash, Hasher};

use super::payload::{
    BannedData, ChatMessageData, DeletedData, Frame, KicksGiftedData, SubscriptionData,
};
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_part::ChatPart;
use crate::chat_update::ChatUpdate;

const MESSAGE: &str = "App\\Events\\ChatMessageEvent";
const DELETED: &str = "App\\Events\\MessageDeletedEvent";
const BANNED: &str = "App\\Events\\UserBannedEvent";
const SUBSCRIPTION: &str = "App\\Events\\SubscriptionEvent";
const KICKS: &str = "KicksGifted";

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
                parts: emotes::parts(&data.content),
                color: data.sender.identity.color,
                badges: data
                    .sender
                    .identity
                    .badges
                    .into_iter()
                    .map(badges::badge)
                    .collect(),
                amount: None,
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
                parts: vec![ChatPart::text(data.months.to_string())],
                color: None,
                badges: Vec::new(),
                amount: None,
                kind: ChatKind::Event,
            }))
        }
        KICKS => {
            let data: KicksGiftedData = serde_json::from_str(frame.text()).ok()?;
            // Gifts carry no id and may arrive on two subscribed topics; the payload identifies them.
            let mut hasher = DefaultHasher::new();
            frame.text().hash(&mut hasher);
            Some(ChatUpdate::Message(ChatMessage {
                id: format!("kicks-{:x}", hasher.finish()),
                platform,
                author: data.sender.username,
                author_id: data.sender.id.to_string(),
                parts: emotes::parts(&data.message),
                color: None,
                badges: Vec::new(),
                amount: Some(format!("{} kicks", data.gift.amount)),
                kind: ChatKind::Event,
            }))
        }
        _ => None,
    }
}

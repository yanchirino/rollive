use rollive_setup::Platform;

use super::badges;
use super::payload::{Item, ItemSnippet};
use super::shortcodes;
use crate::chat_kind::ChatKind;
use crate::chat_message::ChatMessage;
use crate::chat_part::ChatPart;
use crate::chat_update::ChatUpdate;

const TEXT: &str = "textMessageEvent";
const DELETED: &str = "messageDeletedEvent";
/// A placeholder that keeps the id of a message removed since.
const TOMBSTONE: &str = "tombstone";
const BANNED: &str = "userBannedEvent";
const MEMBERS_ONLY: &str = "sponsorOnlyModeStartedEvent";
const EVERYONE: &str = "sponsorOnlyModeEndedEvent";
const POLL: &str = "pollEvent";
const POLL_CLOSED: &str = "closed";
const EVENTS: [&str; 7] = [
    "superChatEvent",
    "superStickerEvent",
    "giftEvent",
    "newSponsorEvent",
    "memberMilestoneChatEvent",
    "membershipGiftingEvent",
    "giftMembershipReceivedEvent",
];

pub fn to_update(item: Item) -> Option<ChatUpdate> {
    let platform = Platform::Youtube;
    let kind = item.snippet.kind.as_str();
    match kind {
        DELETED => {
            let id = item.snippet.message_deleted_details?.deleted_message_id;
            return Some(ChatUpdate::Deleted { platform, id });
        }
        TOMBSTONE => {
            return Some(ChatUpdate::Deleted {
                platform,
                id: item.id,
            });
        }
        BANNED => {
            let author = item
                .snippet
                .user_banned_details?
                .banned_user_details
                .display_name;
            return Some(ChatUpdate::Cleared { platform, author });
        }
        MEMBERS_ONLY | EVERYONE => {
            let on = kind == MEMBERS_ONLY;
            return Some(ChatUpdate::MembersOnly { platform, on });
        }
        _ => {}
    }
    let kind = if kind == TEXT {
        ChatKind::Message
    } else if EVENTS.contains(&kind) || kind == POLL {
        ChatKind::Event
    } else {
        return None;
    };
    let (parts, amount) = content_of(&item.snippet)?;
    let author = item.author_details?;
    Some(ChatUpdate::Message(ChatMessage {
        id: item.id,
        platform,
        badges: badges::of(&author),
        author: author.display_name,
        author_id: author.channel_id,
        parts,
        color: None,
        amount,
        kind,
    }))
}

/// Paid messages carry their amount apart; a Super Sticker's image is not in the API, only its
/// description.
fn content_of(snippet: &ItemSnippet) -> Option<(Vec<ChatPart>, Option<String>)> {
    if let Some(chat) = &snippet.super_chat_details {
        let comment = shortcodes::parts(&chat.user_comment);
        return Some((comment, Some(chat.amount_display_string.clone())));
    }
    if let Some(sticker) = &snippet.super_sticker_details {
        let alt = sticker
            .super_sticker_metadata
            .as_ref()
            .map_or("", |m| m.alt_text.as_str());
        let parts = [alt]
            .into_iter()
            .filter(|a| !a.is_empty())
            .map(ChatPart::text)
            .collect();
        return Some((parts, Some(sticker.amount_display_string.clone())));
    }
    Some((shortcodes::parts(&text_of(snippet)?), None))
}

/// YouTube's own wording when it sends one; polls are silent and only their final tally is
/// shown.
fn text_of(snippet: &ItemSnippet) -> Option<String> {
    if let Some(poll) = &snippet.poll_details {
        if poll.status != POLL_CLOSED {
            return None;
        }
        let tally = poll
            .metadata
            .options
            .iter()
            .map(|o| format!("{} {}", o.option_text, o.tally))
            .collect::<Vec<_>>()
            .join(" · ");
        return Some(format!("{} · {tally}", poll.metadata.question_text));
    }
    if !snippet.display_message.is_empty() {
        return Some(snippet.display_message.clone());
    }
    if let Some(gift) = &snippet.gift_details {
        return Some(match gift.combo_count {
            Some(count) => format!("{} × {count}", gift.gift_name),
            None => gift.gift_name.clone(),
        });
    }
    Some(String::new())
}

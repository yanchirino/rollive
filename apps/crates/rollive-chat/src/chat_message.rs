use rollive_setup::Platform;
use serde::{Deserialize, Serialize};

use crate::badge::Badge;
use crate::chat_kind::ChatKind;
use crate::chat_part::ChatPart;

/// One chat line from any platform, in the shape the panel renders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub platform: Platform,
    pub author: String,
    /// Platform user id, needed to moderate the author.
    pub author_id: String,
    pub parts: Vec<ChatPart>,
    /// Name color chosen by the author, as `#rrggbb`.
    pub color: Option<String>,
    pub badges: Vec<Badge>,
    /// Money or platform currency sent with the line, already formatted.
    pub amount: Option<String>,
    pub kind: ChatKind,
}

impl ChatMessage {
    /// The line as typed, with emotes back as their names.
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .map(|part| match part {
                ChatPart::Text { text } => text.as_str(),
                ChatPart::Emote { name, .. } => name.as_str(),
            })
            .collect()
    }
}

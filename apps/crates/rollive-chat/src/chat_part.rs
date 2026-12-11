use serde::{Deserialize, Serialize};

/// A piece of a chat line: plain text or an emote drawn in its place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ChatPart {
    Text {
        text: String,
    },
    /// Without `url` the panel shows `name`, as YouTube gives no emoji images.
    Emote {
        name: String,
        url: Option<String>,
    },
}

impl ChatPart {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }
}

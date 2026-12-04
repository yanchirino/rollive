use rollive_setup::Platform;
use serde::{Deserialize, Serialize};

use crate::chat_kind::ChatKind;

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
    pub text: String,
    pub kind: ChatKind,
}

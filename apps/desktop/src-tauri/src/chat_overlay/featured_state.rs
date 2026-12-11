use rollive_chat::ChatMessage;
use serde::Serialize;

/// The featured message on screen, those waiting after it and how long the current one has left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FeaturedState {
    pub current: Option<ChatMessage>,
    pub waiting: Vec<ChatMessage>,
    /// `None` while messages stay until taken down.
    pub remaining_ms: Option<u64>,
}

use serde::{Deserialize, Serialize};

/// Whether messages can be posted to a platform's chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ChatReach {
    Open,
    /// YouTube only has a chat while a broadcast runs.
    NotLive,
    /// The account must be linked again.
    Expired,
}

use rollive_chat::ChatReach;
use rollive_setup::Platform;
use serde::Serialize;

/// A linked account and whether its chat takes messages now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChatAccount {
    pub platform: Platform,
    pub reach: ChatReach,
}

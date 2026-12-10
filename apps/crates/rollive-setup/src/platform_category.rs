use serde::{Deserialize, Serialize};

use crate::platform::Platform;

/// A platform's category (Twitch game, YouTube video category, Kick category).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PlatformCategory {
    pub platform: Platform,
    pub id: String,
    pub name: String,
}

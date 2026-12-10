use serde::{Deserialize, Serialize};

/// Shows or hides one scene item; the two form a pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ItemHotkey {
    Show,
    Hide,
}

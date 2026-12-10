use serde::{Deserialize, Serialize};

/// How YouTube rates the stream it receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum StreamHealth {
    Good,
    Ok,
    Bad,
    NoData,
}

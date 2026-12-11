use rollive_setup::Platform;
use serde::Serialize;

use super::failure_reason::FailureReason;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BroadcastFailure {
    pub platform: Platform,
    pub reason: FailureReason,
}

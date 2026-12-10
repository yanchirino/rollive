use serde::{Deserialize, Serialize};

use crate::health_issue::HealthIssue;
use crate::stream_health::StreamHealth;

/// Audience and stream state of a running YouTube broadcast.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BroadcastHealth {
    /// Missing when the channel hides its viewer count.
    pub viewers: Option<u64>,
    pub health: StreamHealth,
    pub issues: Vec<HealthIssue>,
}

use serde::{Deserialize, Serialize};

use crate::health_issue::HealthIssue;
use crate::live_stage::LiveStage;
use crate::stream_health::StreamHealth;

/// What a platform itself reports about the running stream, checked against its API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LiveStatus {
    pub stage: LiveStage,
    /// Missing when the platform hides or does not report the viewer count.
    pub viewers: Option<u64>,
    /// Only YouTube rates the stream it receives.
    pub health: Option<StreamHealth>,
    pub issues: Vec<HealthIssue>,
}

impl LiveStatus {
    pub(crate) fn on_air(on_air: bool, viewers: Option<u64>) -> Self {
        Self {
            stage: if on_air {
                LiveStage::Live
            } else {
                LiveStage::Offline
            },
            viewers: viewers.filter(|_| on_air),
            health: None,
            issues: Vec::new(),
        }
    }
}

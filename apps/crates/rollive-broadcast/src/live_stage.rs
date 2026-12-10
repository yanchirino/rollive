use serde::{Deserialize, Serialize};

/// Where a platform says the stream is, as opposed to whether Rollive is sending it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum LiveStage {
    /// The platform shows nothing on air for the account.
    Offline,
    /// The broadcast exists but the platform has not picked up the stream yet.
    Waiting,
    /// Only the owner can watch it, before going public.
    Preview,
    Live,
    Ended,
}

impl LiveStage {
    /// Maps YouTube's `lifeCycleStatus`.
    pub(crate) fn of_youtube(status: &str) -> Self {
        match status {
            "testStarting" | "testing" => Self::Preview,
            "liveStarting" | "live" => Self::Live,
            "complete" | "revoked" => Self::Ended,
            _ => Self::Waiting,
        }
    }
}

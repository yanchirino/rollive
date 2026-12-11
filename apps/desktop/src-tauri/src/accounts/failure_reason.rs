use serde::Serialize;

/// Why a platform did not take the broadcast's title, category or start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum FailureReason {
    /// The day's API quota is spent; the platform refuses everything until it resets.
    QuotaExceeded,
    Refused,
}

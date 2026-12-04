use serde::Serialize;

/// What the updates group shows before any check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UpdateOverview {
    pub current_version: String,
    pub configured: bool,
}

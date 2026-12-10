use serde::{Deserialize, Serialize};

/// A problem YouTube found in the stream, in YouTube's own localized words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct HealthIssue {
    pub severity: String,
    pub reason: String,
    pub description: String,
}

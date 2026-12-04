use serde::Serialize;

use super::update_info::UpdateInfo;

/// Outcome of looking for a new version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum UpdateStatus {
    /// No signing key is configured, so updates are off.
    Disabled,
    UpToDate,
    Available(UpdateInfo),
    /// The release server could not be reached or answered something unusable.
    Failed,
}

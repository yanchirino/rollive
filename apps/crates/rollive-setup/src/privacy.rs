use serde::{Deserialize, Serialize};

/// Who can watch a broadcast created by Rollive; private by default so tests stay unseen.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Privacy {
    Public,
    Unlisted,
    #[default]
    Private,
}

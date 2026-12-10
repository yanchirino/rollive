use serde::{Deserialize, Serialize};

/// Whether a broadcast's region list names the regions that cannot watch or the only ones
/// that can.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RegionRule {
    #[default]
    Blocked,
    Allowed,
}

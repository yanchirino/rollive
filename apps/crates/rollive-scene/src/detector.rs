use serde::{Deserialize, Serialize};

/// What level an expander reacts to.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Detector {
    /// Average over the last 10 ms.
    #[default]
    Rms,
    Peak,
}

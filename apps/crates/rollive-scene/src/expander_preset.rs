use serde::{Deserialize, Serialize};

/// Starting settings of an expander: gentle expansion or gate-like.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ExpanderPreset {
    #[default]
    Expander,
    Gate,
}

use serde::{Deserialize, Serialize};

/// VideoToolbox spatial adaptive quantization.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SpatialAq {
    #[default]
    Auto,
    Disabled,
    Enabled,
}

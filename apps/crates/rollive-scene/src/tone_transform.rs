use serde::{Deserialize, Serialize};

/// Curve the HDR tone mapping filter applies.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ToneTransform {
    #[default]
    SdrReinhard,
    HdrMaxRgb,
    SdrMaxRgb,
}

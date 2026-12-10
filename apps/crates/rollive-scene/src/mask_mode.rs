use serde::{Deserialize, Serialize};

/// How an image mask combines with the source.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MaskMode {
    /// The image's brightness cuts the source.
    #[default]
    AlphaFromColor,
    /// The image's alpha channel cuts the source.
    AlphaFromAlpha,
    Multiply,
    Add,
    Subtract,
}

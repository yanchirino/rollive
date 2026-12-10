use serde::{Deserialize, Serialize};

/// Backdrop a key removes; `Custom` is packed `0xRRGGBBAA`. Chroma key offers no `Red`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum KeyColor {
    #[default]
    Green,
    Blue,
    Red,
    Magenta,
    Custom(u32),
}

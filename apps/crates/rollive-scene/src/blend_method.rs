use serde::{Deserialize, Serialize};

/// Whether an item blends in linear light or straight on the sRGB-encoded values.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum BlendMethod {
    #[default]
    Default,
    SrgbOff,
}

use serde::{Deserialize, Serialize};

/// Codec produced by a hardware encoder family.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum HardwareCodec {
    #[default]
    H264,
    Hevc,
}

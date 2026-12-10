use serde::{Deserialize, Serialize};

/// NVENC presets from fastest (P1) to slowest (P7).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum NvencPreset {
    P1,
    P2,
    P3,
    P4,
    #[default]
    P5,
    P6,
    P7,
}

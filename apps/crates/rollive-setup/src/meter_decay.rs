use serde::{Deserialize, Serialize};

/// How fast meter bars fall back after a peak.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MeterDecay {
    #[default]
    Fast,
    Medium,
    Slow,
}

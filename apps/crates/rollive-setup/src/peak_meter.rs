use serde::{Deserialize, Serialize};

/// How meters read peaks.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum PeakMeter {
    #[default]
    Sample,
    /// Oversampled to catch peaks between samples; costs more CPU.
    TruePeak,
}

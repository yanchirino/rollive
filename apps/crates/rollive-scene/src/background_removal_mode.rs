use serde::{Deserialize, Serialize};

/// Segmentation model the NVIDIA background removal runs.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum BackgroundRemovalMode {
    #[default]
    Quality,
    Performance,
    QualityChair,
    PerformanceChair,
}

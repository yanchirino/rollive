use serde::{Deserialize, Serialize};

/// Noise suppression engine.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SuppressionMethod {
    /// Light on CPU, tuned by `suppress_level_db`.
    Speex,
    /// Neural speech denoiser; better quality, more CPU.
    #[default]
    RnNoise,
    /// NVIDIA Audio Effects; offered only where its SDK is installed.
    Nvidia,
}

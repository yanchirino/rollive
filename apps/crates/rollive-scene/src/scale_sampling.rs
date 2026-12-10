use serde::{Deserialize, Serialize};

/// How the scale filter resamples the picture.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ScaleSampling {
    Point,
    Bilinear,
    #[default]
    Bicubic,
    Lanczos,
    /// Averages every covered pixel.
    Area,
}

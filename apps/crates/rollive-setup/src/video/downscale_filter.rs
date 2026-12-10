use serde::{Deserialize, Serialize};

/// How the program is resampled from the base to the output resolution.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum DownscaleFilter {
    Bilinear,
    #[default]
    Bicubic,
    Lanczos,
    Area,
}

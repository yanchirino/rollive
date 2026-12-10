use serde::{Deserialize, Serialize};

/// How an item is resampled when drawn at another size; `Disable` leaves it to the compositor.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ScaleFilter {
    #[default]
    Disable,
    Point,
    Bilinear,
    Bicubic,
    Lanczos,
    Area,
}

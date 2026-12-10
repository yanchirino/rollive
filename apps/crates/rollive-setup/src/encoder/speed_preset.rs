use serde::{Deserialize, Serialize};

/// Speed/quality trade-off of QSV and AMF.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SpeedPreset {
    Speed,
    #[default]
    Balanced,
    Quality,
}

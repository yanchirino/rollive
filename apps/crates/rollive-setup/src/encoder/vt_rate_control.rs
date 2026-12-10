use serde::{Deserialize, Serialize};

/// Rate control modes of VideoToolbox H.264 and HEVC.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum VtRateControl {
    Cbr,
    #[default]
    Abr,
    Crf,
}

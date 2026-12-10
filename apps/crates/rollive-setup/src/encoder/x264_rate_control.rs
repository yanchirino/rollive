use serde::{Deserialize, Serialize};

/// Rate control modes of the x264 encoder.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum X264RateControl {
    #[default]
    Cbr,
    Abr,
    Vbr,
    Crf,
}

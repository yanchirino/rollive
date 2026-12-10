use serde::{Deserialize, Serialize};

/// Rate control modes shared by the GPU encoders.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum HardwareRateControl {
    #[default]
    Cbr,
    Vbr,
    Cqp,
}

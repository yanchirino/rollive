use serde::{Deserialize, Serialize};

/// The shape of the video a broadcast carries.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Projection {
    #[default]
    Rectangular,
    #[serde(rename = "360")]
    Spherical,
}

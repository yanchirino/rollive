use serde::{Deserialize, Serialize};

/// x264 profile; `None` lets x264 pick.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum X264Profile {
    #[default]
    None,
    Baseline,
    Main,
    High,
}

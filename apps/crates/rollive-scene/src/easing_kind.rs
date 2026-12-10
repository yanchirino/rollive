use serde::{Deserialize, Serialize};

/// Which ends of a motion an easing curve softens.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum EasingKind {
    /// Linear progress.
    None,
    In,
    Out,
    #[default]
    InOut,
}

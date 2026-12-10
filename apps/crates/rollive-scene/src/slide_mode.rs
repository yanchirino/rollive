use serde::{Deserialize, Serialize};

/// Whether slides advance on their own or only on next/previous.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SlideMode {
    #[default]
    Auto,
    Manual,
}

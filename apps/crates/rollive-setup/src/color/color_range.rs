use serde::{Deserialize, Serialize};

/// Whether samples span the studio range (16–235 at 8 bits) or the full one.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ColorRange {
    #[default]
    Partial,
    Full,
}

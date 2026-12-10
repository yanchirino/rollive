use serde::{Deserialize, Serialize};

/// The YUV range a media source decodes with; `Auto` trusts what the file declares.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MediaColorRange {
    #[default]
    Auto,
    Partial,
    Full,
}

use serde::{Deserialize, Serialize};

/// Whether recordings reuse the streaming encoder or run their own.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RecordingQuality {
    #[default]
    SameAsStream,
    Own,
}

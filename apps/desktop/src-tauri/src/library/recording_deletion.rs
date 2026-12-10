/// A recording to delete: its file, or the ISO session folder holding it.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RecordingDeletion {
    pub(super) path: String,
    pub(super) folder: Option<String>,
}

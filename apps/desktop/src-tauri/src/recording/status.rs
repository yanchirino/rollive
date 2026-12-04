use serde::Serialize;

#[allow(
    clippy::struct_excessive_bools,
    reason = "independent flags the recording bar shows"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatus {
    pub active: bool,
    pub paused: bool,
    /// Unix milliseconds when the current recording started.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub started_at: Option<i64>,
    /// Files written by the last finished recording (several when split).
    pub files: Vec<String>,
    /// The chosen video encoder did not open and x264 records instead.
    pub fallback: bool,
    /// The disk cannot keep up: the recording's queue filled and its encoders wait for it.
    pub slow_disk: bool,
}

use serde::Serialize;

/// A newer stable release than the running one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    /// The release text, as Markdown.
    pub notes: String,
    /// When it was published, in Unix milliseconds.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub published_at: Option<i64>,
}

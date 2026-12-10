use serde::{Deserialize, Serialize};

/// Why an image cannot be a YouTube thumbnail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ThumbnailIssue {
    Unreadable,
    /// Only JPEG and PNG are taken.
    Format,
    TooHeavy,
    TooSmall,
    NotWidescreen,
}

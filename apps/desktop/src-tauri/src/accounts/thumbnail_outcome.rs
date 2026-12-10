use serde::Serialize;

/// What became of the setup's YouTube thumbnail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ThumbnailOutcome {
    Sent,
    /// No thumbnail chosen, or no broadcast yet to put it on.
    Skipped,
    /// The channel may not use custom thumbnails until it is verified.
    Refused,
    Invalid,
    Failed,
}

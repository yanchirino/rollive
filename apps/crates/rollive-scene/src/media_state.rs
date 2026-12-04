use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum MediaState {
    Playing,
    Paused,
    #[default]
    Stopped,
    Ended,
    /// The input could not be opened; network inputs keep retrying.
    Error,
}

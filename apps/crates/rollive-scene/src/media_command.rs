use serde::{Deserialize, Serialize};

/// A playback control for media sources and slideshows; slideshows ignore `Seek`, media sources
/// ignore `Next` and `Previous`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MediaCommand {
    Play,
    Pause,
    /// Pauses what plays and plays what does not.
    PlayPause,
    Restart,
    Stop,
    Seek {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        ms: u64,
    },
    Next,
    Previous,
}

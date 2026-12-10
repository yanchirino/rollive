use serde::{Deserialize, Serialize};

/// What a slideshow does while it is not active.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SlideshowBehavior {
    #[default]
    AlwaysPlay,
    /// Starts over from the first slide, with a cut, each time it becomes active.
    StopRestart,
    PauseUnpause,
}

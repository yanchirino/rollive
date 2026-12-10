use serde::{Deserialize, Serialize};

/// What a hotkey does to one source; mute and unmute form a pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SourceHotkey {
    Mute,
    Unmute,
    /// Silences the source while held.
    PushToMute,
    /// Lets the source be heard while held.
    PushToTalk,
    /// The playback shortcuts act on a media source or slideshow, and only while it shows.
    MediaPlay,
    MediaPause,
    MediaPlayPause,
    MediaRestart,
    MediaStop,
    /// Slideshows in manual mode only.
    SlideNext,
    SlidePrevious,
}

use serde::Serialize;

use crate::marker::Marker;

/// A finished recording as the library lists it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RecordingInfo {
    pub name: String,
    /// The main file (the program in ISO sessions).
    pub path: String,
    /// The session folder for ISO recordings.
    pub folder: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub size_bytes: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub duration_ms: i64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub codec: String,
    pub recovered: bool,
    /// Saved from the replay buffer.
    pub replay: bool,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub modified_ms: i64,
    pub markers: Vec<Marker>,
    pub iso_tracks: Vec<String>,
}

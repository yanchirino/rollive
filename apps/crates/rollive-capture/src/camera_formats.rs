use rollive_scene::SessionPreset;

use crate::camera_mode::CameraMode;

/// What a camera can be opened with: the session presets it accepts and its own modes.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CameraFormats {
    pub presets: Vec<SessionPreset>,
    pub modes: Vec<CameraMode>,
}

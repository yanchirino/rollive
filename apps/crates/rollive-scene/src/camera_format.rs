use serde::{Deserialize, Serialize};

use crate::session_preset::SessionPreset;

/// How a camera is opened: a session preset (`High` by default) or one exact device mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CameraFormat {
    Preset { preset: SessionPreset },
    Mode { width: u32, height: u32, fps: u32 },
}

impl Default for CameraFormat {
    fn default() -> Self {
        Self::Preset {
            preset: SessionPreset::default(),
        }
    }
}

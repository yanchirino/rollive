use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct RoomSettings {
    pub waiting_room: bool,
    pub allow_audio_only: bool,
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            waiting_room: true,
            allow_audio_only: false,
        }
    }
}

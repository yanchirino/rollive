use serde::{Deserialize, Serialize};

/// Second audio track sent to Twitch for the VOD; `track` is the mixed track, 1…6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct VodTrack {
    pub enabled: bool,
    pub track: u32,
}

impl Default for VodTrack {
    fn default() -> Self {
        Self {
            enabled: false,
            track: 2,
        }
    }
}

impl VodTrack {
    /// Zero-based mixed track index.
    pub fn index(self) -> usize {
        self.track.saturating_sub(1) as usize
    }
}

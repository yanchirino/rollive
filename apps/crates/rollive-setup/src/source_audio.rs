use rollive_scene::Monitoring;
use serde::{Deserialize, Serialize};

use crate::push_key::PushKey;
use crate::track_bit::track_bit;

pub const TRACK_COUNT: usize = 6;
const ALL_TRACKS: u8 = (1 << TRACK_COUNT) - 1;

/// Mixer settings of one audio source.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct SourceAudio {
    pub volume_db: f32,
    pub muted: bool,
    pub monitoring: Monitoring,
    pub mono: bool,
    /// -1 = left, 0 = center, 1 = right.
    pub balance: f32,
    /// Positive values delay the source's audio, negative ones advance it (−950…20000).
    pub sync_offset_ms: i32,
    /// Bit `n` set = the source feeds output track `n + 1`.
    pub tracks: u8,
    pub push_to_talk: PushKey,
    pub push_to_mute: PushKey,
}

impl SourceAudio {
    pub fn on_track(&self, track: usize) -> bool {
        track_bit(self.tracks, track)
    }
}

impl Default for SourceAudio {
    fn default() -> Self {
        Self {
            volume_db: 0.0,
            muted: false,
            monitoring: Monitoring::Off,
            mono: false,
            balance: 0.0,
            sync_offset_ms: 0,
            tracks: ALL_TRACKS,
            push_to_talk: PushKey::default(),
            push_to_mute: PushKey::default(),
        }
    }
}

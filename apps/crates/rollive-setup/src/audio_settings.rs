use std::collections::HashMap;

use rollive_scene::SourceId;
use serde::{Deserialize, Serialize};

use crate::audio_options::AudioOptions;
use crate::source_audio::{SourceAudio, TRACK_COUNT};

/// Per-source mixer state; sources without an entry use the defaults.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct AudioSettings {
    pub sources: HashMap<SourceId, SourceAudio>,
    /// Names written into the recording's audio tracks; blank uses the track number.
    pub track_names: [String; TRACK_COUNT],
    pub options: AudioOptions,
}

impl AudioSettings {
    pub fn source(&self, id: SourceId) -> SourceAudio {
        self.sources.get(&id).copied().unwrap_or_default()
    }
}

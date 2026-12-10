use serde::{Deserialize, Serialize};

use super::recording_container::RecordingContainer;
use super::recording_quality::RecordingQuality;
use super::replay_settings::ReplaySettings;
use crate::encoder::VideoEncoderSettings;
use crate::source_audio::TRACK_COUNT;
use crate::track_bit::track_bit;

pub const DEFAULT_FILENAME_FORMAT: &str = "%CCYY-%MM-%DD %hh-%mm-%ss";

/// Where and how recordings are written. `encoder` applies with `RecordingQuality::Own`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct RecordingSettings {
    /// Empty means the system Movies folder.
    pub folder: String,
    pub quality: RecordingQuality,
    pub encoder: VideoEncoderSettings,
    pub audio_kbps: u32,
    pub container: RecordingContainer,
    /// Start a new file every N minutes of media; 0 disables splitting by time.
    pub split_minutes: u32,
    /// Start a new file every N MB written; 0 disables it. Only one of the two splits is used.
    pub split_megabytes: u32,
    pub filename_format: String,
    pub allow_spaces: bool,
    /// Also record every source separately, plus an FCPXML timeline.
    pub iso: bool,
    pub replay: ReplaySettings,
    /// Bit `n` set = mixed track `n + 1` is written to the file.
    pub tracks: u8,
}

impl Default for RecordingSettings {
    fn default() -> Self {
        Self {
            folder: String::new(),
            quality: RecordingQuality::SameAsStream,
            encoder: VideoEncoderSettings::default(),
            audio_kbps: 160,
            container: RecordingContainer::default(),
            split_minutes: 0,
            split_megabytes: 0,
            filename_format: DEFAULT_FILENAME_FORMAT.into(),
            allow_spaces: true,
            iso: false,
            replay: ReplaySettings::default(),
            tracks: 1,
        }
    }
}

impl RecordingSettings {
    /// Indexes of the mixed tracks written to the file, at least the first one.
    pub fn track_indexes(&self) -> Vec<usize> {
        let picked: Vec<usize> = (0..TRACK_COUNT)
            .filter(|t| track_bit(self.tracks, *t))
            .collect();
        if picked.is_empty() { vec![0] } else { picked }
    }
}

use serde::{Deserialize, Serialize};

/// File format of recordings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum RecordingContainer {
    Flv,
    Mkv,
    Mp4,
    Mov,
    HybridMp4,
    HybridMov,
    FragmentedMp4,
    FragmentedMov,
    MpegTs,
}

impl Default for RecordingContainer {
    fn default() -> Self {
        if cfg!(target_os = "macos") {
            Self::HybridMov
        } else {
            Self::HybridMp4
        }
    }
}

impl RecordingContainer {
    pub const ALL: [Self; 9] = [
        Self::Flv,
        Self::Mkv,
        Self::Mp4,
        Self::Mov,
        Self::HybridMp4,
        Self::HybridMov,
        Self::FragmentedMp4,
        Self::FragmentedMov,
        Self::MpegTs,
    ];

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Flv => "flv",
            Self::Mkv => "mkv",
            Self::Mp4 | Self::HybridMp4 | Self::FragmentedMp4 => "mp4",
            Self::Mov | Self::HybridMov | Self::FragmentedMov => "mov",
            Self::MpegTs => "ts",
        }
    }
}

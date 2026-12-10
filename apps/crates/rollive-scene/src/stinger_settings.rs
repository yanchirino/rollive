use serde::{Deserialize, Serialize};

use crate::audio_fade_style::AudioFadeStyle;
use crate::matte_layout::MatteLayout;
use crate::media_settings::MediaSettings;
use crate::monitoring::Monitoring;
use crate::track_matte::TrackMatte;
use crate::transition_point::TransitionPoint;

/// A video played over the switch, with its own sound; the scenes swap at `point`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct StingerSettings {
    pub path: String,
    pub point: TransitionPoint,
    pub hw_decode: bool,
    /// Holds the whole clip decoded in memory while it is the current transition, so it plays
    /// without reading the disk.
    pub preload: bool,
    pub monitoring: Monitoring,
    pub audio_fade: AudioFadeStyle,
    pub matte: Option<TrackMatte>,
}

impl StingerSettings {
    /// The matte's own file, when it is not inside the clip.
    pub fn separate_matte(&self) -> Option<&str> {
        self.matte
            .as_ref()
            .filter(|m| m.layout == MatteLayout::SeparateFile)
            .map(|m| m.path.as_str())
    }

    /// How to decode `path`, the clip or its separate matte.
    pub fn media(&self, path: &str) -> MediaSettings {
        MediaSettings {
            hw_decode: self.hw_decode,
            ..MediaSettings::local(path)
        }
    }
}

impl Default for StingerSettings {
    fn default() -> Self {
        Self {
            path: String::new(),
            point: TransitionPoint::default(),
            hw_decode: true,
            preload: false,
            monitoring: Monitoring::Off,
            audio_fade: AudioFadeStyle::default(),
            matte: None,
        }
    }
}

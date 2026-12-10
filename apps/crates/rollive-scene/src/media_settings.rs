use serde::{Deserialize, Serialize};

use crate::media_color_range::MediaColorRange;
use crate::media_input::MediaInput;

/// A media file or stream. One playback clock drives its video and audio; it is active while on
/// air. Looping and speed only apply to local files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent switches of the saved settings"
)]
pub struct MediaSettings {
    pub input: MediaInput,
    pub looped: bool,
    /// Plays from the start each time it becomes active and stops when it stops being active;
    /// without it, it plays regardless and carries on where it was.
    pub restart_on_activate: bool,
    /// Shows nothing once the media ends or stops instead of holding the last frame.
    pub clear_on_media_end: bool,
    /// Releases the file while inactive.
    pub close_when_inactive: bool,
    pub hw_decode: bool,
    /// Within `SPEED_PERCENT_RANGE`; anything else plays at 100 %.
    pub speed_percent: u32,
    pub color_range: MediaColorRange,
    /// Premultiplies alpha in linear light instead of on the encoded values.
    pub linear_alpha: bool,
}

pub const SPEED_PERCENT_RANGE: std::ops::RangeInclusive<u32> = 1..=200;
pub const NORMAL_SPEED_PERCENT: u32 = 100;

impl MediaSettings {
    pub fn local(path: &str) -> Self {
        Self {
            input: MediaInput::local(path),
            ..Self::default()
        }
    }

    /// The speed playback runs at: what was set for local files within range, 100 % otherwise.
    pub fn effective_speed_percent(&self) -> u32 {
        if self.input.is_local() && SPEED_PERCENT_RANGE.contains(&self.speed_percent) {
            self.speed_percent
        } else {
            NORMAL_SPEED_PERCENT
        }
    }

    /// Network inputs never loop.
    pub fn effective_looped(&self) -> bool {
        self.looped && self.input.is_local()
    }

    pub(crate) fn sanitized(self) -> Self {
        Self {
            input: self.input.sanitized(),
            speed_percent: if SPEED_PERCENT_RANGE.contains(&self.speed_percent) {
                self.speed_percent
            } else {
                NORMAL_SPEED_PERCENT
            },
            ..self
        }
    }
}

impl Default for MediaSettings {
    fn default() -> Self {
        Self {
            input: MediaInput::default(),
            looped: false,
            restart_on_activate: true,
            clear_on_media_end: true,
            close_when_inactive: false,
            hw_decode: false,
            speed_percent: NORMAL_SPEED_PERCENT,
            color_range: MediaColorRange::Auto,
            linear_alpha: false,
        }
    }
}

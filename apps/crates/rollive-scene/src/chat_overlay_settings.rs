use serde::{Deserialize, Serialize};

use crate::clamp_to::clamp_to;
use crate::overlay_style::OverlayStyle;
use crate::platform::Platform;
use crate::text_font::TextFont;

/// The audience's chat drawn on screen at `width`×`height`, newest line at the bottom.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ChatOverlaySettings {
    pub style: OverlayStyle,
    pub platforms: Vec<Platform>,
    /// Within `CHAT_LINES_RANGE`.
    pub max_lines: u32,
    /// Seconds a line stays before fading; within `CHAT_FADE_RANGE`, 0 keeps it.
    pub fade_s: u32,
    /// Background of the panel style as `0xRRGGBBAA`.
    pub background: u32,
    pub font: TextFont,
    pub width: u32,
    pub height: u32,
}

pub const CHAT_LINES_RANGE: std::ops::RangeInclusive<u32> = 1..=50;
pub const CHAT_FADE_RANGE: std::ops::RangeInclusive<u32> = 0..=600;
/// Allowed width and height of a chat or featured-message source.
pub const OVERLAY_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=4096;

impl ChatOverlaySettings {
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            max_lines: clamp_to(self.max_lines, &CHAT_LINES_RANGE),
            fade_s: clamp_to(self.fade_s, &CHAT_FADE_RANGE),
            width: clamp_to(self.width, &OVERLAY_SIZE_RANGE),
            height: clamp_to(self.height, &OVERLAY_SIZE_RANGE),
            ..self
        }
    }
}

impl Default for ChatOverlaySettings {
    fn default() -> Self {
        Self {
            style: OverlayStyle::Panel,
            platforms: Platform::with_accounts().to_vec(),
            max_lines: *CHAT_LINES_RANGE.end(),
            fade_s: 0,
            background: 0x0b0d_1061,
            font: TextFont {
                size: 13.0,
                ..TextFont::default()
            },
            width: 400,
            height: 600,
        }
    }
}

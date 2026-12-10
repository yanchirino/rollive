use serde::{Deserialize, Serialize};

use crate::clamp_to::clamp_to;
use crate::color_constants::OPAQUE_WHITE;
use crate::text_font::TextFont;
use crate::text_input::TextInput;

/// Text painted with a vertical gradient from `color1` (top) to `color2` (bottom), packed
/// `0xRRGGBBAA`. Outline and shadow are black and grow the source by 4 px, or 6 px with both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent switches of the saved settings"
)]
pub struct TextSettings {
    pub input: TextInput,
    pub font: TextFont,
    pub color1: u32,
    pub color2: u32,
    pub outline: bool,
    pub drop_shadow: bool,
    /// Within `TEXT_WIDTH_RANGE`; widths under `MIN_TEXT_WIDTH` leave the text at its own width.
    pub custom_width: u32,
    /// Breaks lines longer than the custom width.
    pub word_wrap: bool,
    /// Shows only the last `log_lines` lines of a text file.
    pub log_mode: bool,
    /// Within `LOG_LINES_RANGE`.
    pub log_lines: u32,
    pub antialiasing: bool,
}

pub const TEXT_WIDTH_RANGE: std::ops::RangeInclusive<u32> = 0..=4096;
pub const MIN_TEXT_WIDTH: u32 = 100;
pub const LOG_LINES_RANGE: std::ops::RangeInclusive<u32> = 1..=1000;

impl TextSettings {
    pub fn manual(text: &str) -> Self {
        Self {
            input: TextInput::Manual { text: text.into() },
            ..Self::default()
        }
    }

    /// The wrapping width, when the custom width applies.
    pub fn wrap_width(&self) -> Option<u32> {
        (self.custom_width >= MIN_TEXT_WIDTH).then_some(self.custom_width)
    }

    pub(crate) fn sanitized(self) -> Self {
        Self {
            custom_width: self.custom_width.min(*TEXT_WIDTH_RANGE.end()),
            log_lines: clamp_to(self.log_lines, &LOG_LINES_RANGE),
            ..self
        }
    }
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            input: TextInput::default(),
            font: TextFont::default(),
            color1: OPAQUE_WHITE,
            color2: OPAQUE_WHITE,
            outline: false,
            drop_shadow: false,
            custom_width: 0,
            word_wrap: false,
            log_mode: false,
            log_lines: 6,
            antialiasing: true,
        }
    }
}

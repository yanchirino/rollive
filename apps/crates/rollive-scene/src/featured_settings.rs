use serde::{Deserialize, Serialize};

use crate::chat_overlay_settings::OVERLAY_SIZE_RANGE;
use crate::clamp_to::clamp_to;
use crate::overlay_style::OverlayStyle;
use crate::text_font::TextFont;

/// The featured chat message drawn as a card at `width`×`height`; empty while none is featured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct FeaturedSettings {
    pub style: OverlayStyle,
    /// Edge and timer colour as `0xRRGGBBAA`.
    pub accent: u32,
    pub font: TextFont,
    pub width: u32,
    pub height: u32,
}

impl FeaturedSettings {
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            width: clamp_to(self.width, &OVERLAY_SIZE_RANGE),
            height: clamp_to(self.height, &OVERLAY_SIZE_RANGE),
            ..self
        }
    }
}

impl Default for FeaturedSettings {
    fn default() -> Self {
        Self {
            style: OverlayStyle::Banner,
            accent: 0x00ae_ffff,
            font: TextFont {
                size: 18.0,
                ..TextFont::default()
            },
            width: 800,
            height: 160,
        }
    }
}

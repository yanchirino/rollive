use serde::{Deserialize, Serialize};

/// A system font: `face` is the family, `style` its style name (`Regular`, `Bold Italic`…) and
/// `size` the pixel size. An empty face means the system's default family.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct TextFont {
    pub face: String,
    pub style: String,
    pub size: f32,
}

#[cfg(target_os = "macos")]
pub const DEFAULT_FONT_FACE: &str = "Helvetica";
#[cfg(target_os = "windows")]
pub const DEFAULT_FONT_FACE: &str = "Arial";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const DEFAULT_FONT_FACE: &str = "Sans Serif";
const DEFAULT_FONT_STYLE: &str = "Regular";
const DEFAULT_FONT_SIZE: f32 = 256.0;

impl Default for TextFont {
    fn default() -> Self {
        Self {
            face: DEFAULT_FONT_FACE.into(),
            style: DEFAULT_FONT_STYLE.into(),
            size: DEFAULT_FONT_SIZE,
        }
    }
}

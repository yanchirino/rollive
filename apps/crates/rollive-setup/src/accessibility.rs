use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Accessibility {
    pub ui_scale: f32,
    pub chat_scale: f32,
    pub high_contrast: bool,
    pub reduce_motion: bool,
    pub always_show_focus: bool,
}

impl Default for Accessibility {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            chat_scale: 1.0,
            high_contrast: false,
            reduce_motion: false,
            always_show_focus: false,
        }
    }
}

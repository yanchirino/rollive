use serde::{Deserialize, Serialize};

use crate::luma_image::LumaImage;

const DEFAULT_SOFTNESS: f32 = 0.03;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct LumaWipeSettings {
    pub image: LumaImage,
    pub softness: f32,
    pub invert: bool,
}

impl Default for LumaWipeSettings {
    fn default() -> Self {
        Self {
            image: LumaImage::default(),
            softness: DEFAULT_SOFTNESS,
            invert: false,
        }
    }
}

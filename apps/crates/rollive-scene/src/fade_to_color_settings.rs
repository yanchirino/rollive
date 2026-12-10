use serde::{Deserialize, Serialize};

use crate::color_constants::OPAQUE_BLACK;
use crate::switch_fraction::switch_fraction;

pub const SWITCH_POINT_MAX: u32 = 100;
pub(crate) const HALFWAY: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct FadeToColorSettings {
    /// Packed `0xRRGGBBAA`; the alpha is ignored, the colour is always opaque.
    pub rgba: u32,
    /// Percent of the duration at which the colour is fully shown and the scenes swap.
    pub switch_point: u32,
}

impl FadeToColorSettings {
    /// The switch point as a fraction of the transition.
    pub fn switch_fraction(&self) -> f32 {
        switch_fraction(self.switch_point)
    }
}

impl Default for FadeToColorSettings {
    fn default() -> Self {
        Self {
            rgba: OPAQUE_BLACK,
            switch_point: HALFWAY,
        }
    }
}

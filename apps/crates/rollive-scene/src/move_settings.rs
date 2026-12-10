use serde::{Deserialize, Serialize};

use crate::fade_to_color_settings::HALFWAY;
use crate::move_path::MovePath;
use crate::move_side::MoveSide;
use crate::switch_fraction::switch_fraction;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct MoveSettings {
    /// Items in both scenes.
    pub matched: MovePath,
    /// Items only in the incoming scene.
    pub appearing: MoveSide,
    /// Items only in the leaving scene.
    pub disappearing: MoveSide,
    /// Percent of the duration at which items swap to the incoming scene's sources and layers.
    pub switch_point: u32,
}

impl MoveSettings {
    pub fn switch_fraction(&self) -> f32 {
        switch_fraction(self.switch_point)
    }
}

impl Default for MoveSettings {
    fn default() -> Self {
        Self {
            matched: MovePath::default(),
            appearing: MoveSide::appearing(),
            disappearing: MoveSide::disappearing(),
            switch_point: HALFWAY,
        }
    }
}

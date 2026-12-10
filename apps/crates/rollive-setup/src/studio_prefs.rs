use serde::{Deserialize, Serialize};

/// Studio-mode take options, kept per user rather than per setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct StudioPrefs {
    /// The program gets a private copy of the taken scene.
    pub scene_duplication: bool,
    /// Duplicable sources are copied too; only applies with `scene_duplication`.
    pub edit_properties: bool,
    /// After a take, the old program scene is cued in the preview.
    pub swap_scenes: bool,
}

impl Default for StudioPrefs {
    fn default() -> Self {
        Self {
            scene_duplication: true,
            edit_properties: false,
            swap_scenes: true,
        }
    }
}

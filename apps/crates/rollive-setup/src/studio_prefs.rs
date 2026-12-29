use serde::{Deserialize, Serialize};

/// Legacy studio take options retained in preferences files for compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct StudioPrefs {
    pub scene_duplication: bool,
    pub edit_properties: bool,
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

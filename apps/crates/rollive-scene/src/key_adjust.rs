use serde::{Deserialize, Serialize};

/// Correction applied to what a key leaves: opacity 0…1, contrast −4…4, brightness −1…1 and
/// gamma −1…1, all neutral at their default.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct KeyAdjust {
    pub opacity: f32,
    pub contrast: f32,
    pub brightness: f32,
    pub gamma: f32,
}

impl Default for KeyAdjust {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            contrast: 0.0,
            brightness: 0.0,
            gamma: 0.0,
        }
    }
}

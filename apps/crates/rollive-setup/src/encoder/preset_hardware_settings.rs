use serde::{Deserialize, Serialize};

use super::hardware_codec::HardwareCodec;
use super::hardware_settings::HardwareSettings;
use super::speed_preset::SpeedPreset;

/// A GPU encoder tuned by one speed/quality preset, as AMF and Quick Sync are.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct PresetHardwareSettings {
    pub preset: SpeedPreset,
    #[serde(flatten)]
    pub common: HardwareSettings,
}

impl PresetHardwareSettings {
    pub fn for_codec(codec: HardwareCodec) -> Self {
        Self {
            preset: SpeedPreset::default(),
            common: HardwareSettings::for_codec(codec),
        }
    }
}

use serde::{Deserialize, Serialize};

use super::hardware_codec::HardwareCodec;
use super::hardware_settings::HardwareSettings;
use super::nvenc_preset::NvencPreset;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct NvencSettings {
    pub preset: NvencPreset,
    #[serde(flatten)]
    pub common: HardwareSettings,
}

impl NvencSettings {
    pub fn for_codec(codec: HardwareCodec) -> Self {
        Self {
            preset: NvencPreset::default(),
            common: HardwareSettings::for_codec(codec),
        }
    }
}

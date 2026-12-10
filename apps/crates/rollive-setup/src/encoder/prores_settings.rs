use serde::{Deserialize, Serialize};

use super::prores_variant::ProResVariant;

/// Apple ProRes through VideoToolbox; recording only.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ProResSettings {
    pub variant: ProResVariant,
}

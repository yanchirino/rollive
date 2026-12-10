use serde::{Deserialize, Serialize};

/// Holds every packet `seconds` (1…1800) before sending; `preserve` resumes from the cut point
/// after a reconnect instead of jumping to live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct StreamDelay {
    pub enabled: bool,
    pub seconds: u32,
    pub preserve: bool,
}

impl Default for StreamDelay {
    fn default() -> Self {
        Self {
            enabled: false,
            seconds: 20,
            preserve: true,
        }
    }
}

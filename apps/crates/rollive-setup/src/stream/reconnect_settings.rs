use serde::{Deserialize, Serialize};

/// Retries after a destination drops. Ranges: first wait 1…30 s, 1…10 000 retries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ReconnectSettings {
    pub enabled: bool,
    pub retry_delay_s: u32,
    pub max_retries: u32,
}

impl Default for ReconnectSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            retry_delay_s: 2,
            max_retries: 25,
        }
    }
}

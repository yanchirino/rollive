use serde::{Deserialize, Serialize};

const DEFAULT_REPLAY_PREFIX: &str = "Repetición";

/// Keeps the last `seconds` (1…21 600) of encoded program, at most `megabytes` (1…65 536), ready
/// to save as `prefix <file name> suffix`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ReplaySettings {
    pub enabled: bool,
    pub seconds: u32,
    pub megabytes: u32,
    pub prefix: String,
    pub suffix: String,
}

impl Default for ReplaySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            seconds: 20,
            megabytes: 512,
            prefix: DEFAULT_REPLAY_PREFIX.into(),
            suffix: String::new(),
        }
    }
}

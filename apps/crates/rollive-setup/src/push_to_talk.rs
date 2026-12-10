use serde::{Deserialize, Serialize};

/// The app-wide push-to-talk older versions saved in the preferences; it now lives on each
/// microphone as a [`crate::PushKey`] and is only read to carry it over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct PushToTalk {
    pub enabled: bool,
    pub release_ms: u32,
}

impl Default for PushToTalk {
    fn default() -> Self {
        Self {
            enabled: false,
            release_ms: 200,
        }
    }
}

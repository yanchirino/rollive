use serde::{Deserialize, Serialize};

/// Typed text, or a file read again whenever it changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TextInput {
    Manual { text: String },
    File { path: String },
}

impl Default for TextInput {
    fn default() -> Self {
        Self::Manual {
            text: String::new(),
        }
    }
}

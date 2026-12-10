use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BrowserInput {
    Url { url: String },
    LocalFile { path: String },
}

impl Default for BrowserInput {
    fn default() -> Self {
        Self::Url { url: String::new() }
    }
}

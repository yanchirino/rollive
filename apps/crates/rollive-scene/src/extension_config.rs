use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// An installed extension by its manifest id, with the value of each property by key; missing
/// keys take the manifest default.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ExtensionConfig {
    pub extension: String,
    pub properties: BTreeMap<String, f64>,
}

use serde::{Deserialize, Serialize};

/// A still or animated image, reloaded when its file changes while shown.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct ImageSettings {
    pub path: String,
    /// Frees the decoded image while no view shows it.
    pub unload_when_hidden: bool,
    /// Premultiplies alpha in linear light instead of on the encoded values.
    pub linear_alpha: bool,
}

impl ImageSettings {
    pub fn file(path: &str) -> Self {
        Self {
            path: path.into(),
            ..Self::default()
        }
    }
}

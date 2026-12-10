use serde::{Deserialize, Serialize};

/// A key with its modifiers in accelerator syntax, e.g. `CmdOrCtrl+Shift+S`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct KeyCombo(pub String);

impl KeyCombo {
    pub fn new(keys: &str) -> Self {
        Self(keys.into())
    }
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum WizardUsage {
    Stream,
    Record,
    Both,
}

impl WizardUsage {
    pub fn streams(self) -> bool {
        matches!(self, Self::Stream | Self::Both)
    }
}

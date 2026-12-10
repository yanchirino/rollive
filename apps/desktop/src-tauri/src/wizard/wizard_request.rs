use serde::Deserialize;

use super::wizard_usage::WizardUsage;

/// What the user asked for; the recommendation never exceeds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct WizardRequest {
    pub usage: WizardUsage,
    pub max_height: u32,
    pub fps: u32,
}

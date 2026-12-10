use serde::{Deserialize, Serialize};

/// Transfer curve assumed for SDR content shown on an HDR canvas.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SdrGamma {
    #[default]
    Srgb,
    /// A pure power curve with the filter's `power` exponent.
    Power,
}

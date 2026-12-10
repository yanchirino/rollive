use serde::{Deserialize, Serialize};

/// How far viewers trail the stream; lower latency trades away resolution and features.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum YoutubeLatency {
    Normal,
    #[default]
    Low,
    UltraLow,
}

use rollive_setup::Platform;
use serde::Serialize;

/// How sending one message went on one platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChatDelivery {
    pub platform: Platform,
    /// Why the platform refused it; `None` once it accepted.
    pub error: Option<String>,
}

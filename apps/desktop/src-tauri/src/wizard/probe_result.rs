use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub id: Uuid,
    /// TCP connect time; `None` for UDP transports or unreachable servers.
    pub latency_ms: Option<u32>,
    pub upload_kbps: u32,
}

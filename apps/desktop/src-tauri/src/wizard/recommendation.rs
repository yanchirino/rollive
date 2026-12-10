use serde::{Deserialize, Serialize};

use super::probe_result::ProbeResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub output_width: u32,
    pub output_height: u32,
    pub fps: u32,
    pub stream_kbps: u32,
    pub record_kbps: u32,
    pub hardware_encoder: bool,
    #[serde(skip_deserializing)]
    pub probes: Vec<ProbeResult>,
}

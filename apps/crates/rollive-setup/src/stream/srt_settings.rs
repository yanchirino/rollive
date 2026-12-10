use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// SRT caller options; the passphrase lives in the OS keychain with the destination's secret.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct SrtSettings {
    pub stream_id: String,
    pub latency_ms: u32,
}

impl SrtSettings {
    pub const LATENCY_RANGE_MS: RangeInclusive<u32> = 20..=8000;
    /// Bytes a passphrase may have; outside this range the handshake cannot encrypt.
    pub const PASSPHRASE_LEN: RangeInclusive<usize> = 10..=79;
}

impl Default for SrtSettings {
    fn default() -> Self {
        Self {
            stream_id: String::new(),
            latency_ms: 120,
        }
    }
}

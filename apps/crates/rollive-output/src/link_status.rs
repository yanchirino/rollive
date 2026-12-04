use serde::{Deserialize, Serialize};

use crate::link_state::LinkState;

/// Live numbers for one destination; carries no URL because URLs embed the stream key.
/// `congestion` is the buffered video over the drop threshold, 0…1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LinkStatus {
    pub state: LinkState,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub bytes_sent: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub sent_packets: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub dropped_packets: u64,
    pub attempt: u32,
    pub congestion: f32,
    /// Buffered video waiting to be sent.
    pub buffered_ms: u32,
}

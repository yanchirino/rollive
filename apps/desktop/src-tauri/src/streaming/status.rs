use serde::Serialize;
use uuid::Uuid;

use super::destination_link::DestinationLink;

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct StreamingStatus {
    pub active: bool,
    /// Unix milliseconds when the stream started.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub started_at: Option<i64>,
    /// One entry per enabled destination, in setup order.
    pub links: Vec<DestinationLink>,
    /// Destinations that keep the vertical canvas until the stream stops, even switched off.
    pub vertical: Vec<Uuid>,
    /// The chosen video encoder did not open and x264 streams instead.
    pub fallback: bool,
}

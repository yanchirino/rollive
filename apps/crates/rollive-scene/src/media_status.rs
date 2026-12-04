use serde::{Deserialize, Serialize};

use crate::media_state::MediaState;
use crate::slide_position::SlidePosition;
use crate::source_id::SourceId;

/// Where a media source or slideshow is: time for media, slide for slideshows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MediaStatus {
    pub source: SourceId,
    pub state: MediaState,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub position_ms: u64,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub duration_ms: Option<u64>,
    pub slide: Option<SlidePosition>,
}

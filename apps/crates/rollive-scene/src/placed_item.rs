use serde::{Deserialize, Serialize};

use crate::source_id::SourceId;
use crate::transform::Transform;

/// An existing source placed in a scene being created.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlacedItem {
    pub source: SourceId,
    pub transform: Transform,
}

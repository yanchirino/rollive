use serde::{Deserialize, Serialize};

use crate::source_id::SourceId;

/// The pixel size a source arrives at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SourceSize {
    pub source: SourceId,
    pub width: u32,
    pub height: u32,
}

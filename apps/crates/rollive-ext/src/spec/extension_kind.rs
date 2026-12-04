use serde::{Deserialize, Serialize};

/// What an extension adds: a source drawn at a fixed size and rate, or a picture filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ExtensionKind {
    Source { width: u32, height: u32, fps: u32 },
    Filter,
}

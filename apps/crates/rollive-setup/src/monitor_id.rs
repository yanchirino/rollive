use serde::{Deserialize, Serialize};

/// A display as it was when a projector was saved: found again by name, then by position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct MonitorId {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

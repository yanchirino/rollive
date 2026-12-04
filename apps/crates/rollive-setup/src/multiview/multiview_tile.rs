use serde::{Deserialize, Serialize};

/// What one multiview cell shows; `index` counts the scene list without groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum MultiviewTile {
    Preview,
    Program,
    Scene { index: u32 },
}

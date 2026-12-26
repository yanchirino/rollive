use serde::{Deserialize, Serialize};

use crate::scene_id::SceneId;

/// The second, upright output canvas: its own size and its own scene on air.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct VerticalCanvas {
    pub width: u32,
    pub height: u32,
    pub program: SceneId,
    #[serde(default)]
    pub preview: Option<SceneId>,
    /// Switching or cueing a scene on either canvas does the same with the scene in that row of
    /// the other's list.
    #[serde(default = "linked")]
    pub linked: bool,
}

fn linked() -> bool {
    true
}

impl VerticalCanvas {
    pub const DEFAULT_SIZE: (u32, u32) = (1080, 1920);

    pub fn size(&self) -> (u32, u32) {
        (self.width.max(1), self.height.max(1))
    }
}

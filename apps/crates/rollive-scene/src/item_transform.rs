use serde::{Deserialize, Serialize};

use crate::scene_item_id::SceneItemId;
use crate::transform::Transform;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ItemTransform {
    pub item: SceneItemId,
    pub transform: Transform,
}

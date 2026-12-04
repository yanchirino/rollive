use serde::{Deserialize, Serialize};

use crate::blend_method::BlendMethod;
use crate::blend_mode::BlendMode;
use crate::item_transition::ItemTransition;
use crate::scale_filter::ScaleFilter;
use crate::scene_item_id::SceneItemId;
use crate::source_id::SourceId;
use crate::transform::Transform;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SceneItem {
    #[serde(default)]
    pub id: SceneItemId,
    pub source: SourceId,
    pub transform: Transform,
    pub visible: bool,
    pub locked: bool,
    #[serde(default)]
    pub scale_filter: ScaleFilter,
    #[serde(default)]
    pub blend_mode: BlendMode,
    #[serde(default)]
    pub blend_method: BlendMethod,
    #[serde(default)]
    pub show_transition: Option<ItemTransition>,
    #[serde(default)]
    pub hide_transition: Option<ItemTransition>,
}

impl SceneItem {
    /// A visible, unlocked item with default compositing.
    pub fn new(source: SourceId, transform: Transform) -> Self {
        Self {
            id: SceneItemId::new(),
            source,
            transform,
            visible: true,
            locked: false,
            scale_filter: ScaleFilter::default(),
            blend_mode: BlendMode::default(),
            blend_method: BlendMethod::default(),
            show_transition: None,
            hide_transition: None,
        }
    }
}

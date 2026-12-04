use serde::{Deserialize, Serialize};

use crate::scene_id::SceneId;
use crate::scene_item::SceneItem;
use crate::scene_item_id::SceneItemId;
use crate::scene_kind::SceneKind;
use crate::scene_transition::SceneTransition;

/// Items are ordered bottom to top: the last item is drawn last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Scene {
    pub id: SceneId,
    pub name: String,
    pub items: Vec<SceneItem>,
    #[serde(default)]
    pub kind: SceneKind,
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(optional = nullable))]
    pub transition: Option<SceneTransition>,
}

impl Scene {
    pub fn new(name: &str, kind: SceneKind) -> Self {
        Self {
            id: SceneId::new(),
            name: name.into(),
            items: Vec::new(),
            kind,
            transition: None,
        }
    }

    pub fn position(&self, item: SceneItemId) -> Option<usize> {
        self.items.iter().position(|i| i.id == item)
    }
}

use crate::scene_item::SceneItem;

/// One item of a move transition's frame: a copy of a scene item at its in-between layout.
#[derive(Debug, Clone, PartialEq)]
pub struct MovedItem {
    pub item: SceneItem,
    pub opacity: f32,
}

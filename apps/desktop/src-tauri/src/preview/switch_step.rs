use rollive_scene::{MovedItem, SceneId};

use crate::transition::TransitionFrame;

/// One frame of a switch from `from` to `to`; `None` is black.
#[derive(Debug, Clone, PartialEq)]
pub struct SwitchStep {
    pub from: Option<SceneId>,
    pub to: Option<SceneId>,
    pub frame: TransitionFrame,
    /// What a move transition draws on the program instead of blending two pictures.
    pub moved: Option<Vec<MovedItem>>,
}

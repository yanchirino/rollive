use rollive_scene::{DEFAULT_TRANSITION_MS, TransitionId};
use serde::{Deserialize, Serialize};

use crate::quick_transition_id::QuickTransitionId;

/// A studio-mode button that takes the preview with its own transition and duration; `to_black`
/// takes the program to black instead, and back to the scene it left when pressed again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct QuickTransition {
    pub id: QuickTransitionId,
    pub transition: TransitionId,
    pub duration_ms: u32,
    #[serde(default)]
    pub to_black: bool,
}

impl QuickTransition {
    pub fn new(transition: TransitionId, to_black: bool) -> Self {
        Self {
            id: QuickTransitionId::new(),
            transition,
            duration_ms: DEFAULT_TRANSITION_MS,
            to_black,
        }
    }
}

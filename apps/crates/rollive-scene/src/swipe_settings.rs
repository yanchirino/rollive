use serde::{Deserialize, Serialize};

use crate::transition_direction::TransitionDirection;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct SwipeSettings {
    pub direction: TransitionDirection,
    /// The incoming scene swipes in over the leaving one instead of the leaving one swiping out.
    pub swipe_in: bool,
}

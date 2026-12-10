use serde::{Deserialize, Serialize};

use crate::transition_id::TransitionId;

pub const DEFAULT_TRANSITION_MS: u32 = 300;
pub const TRANSITION_DURATION_RANGE: std::ops::RangeInclusive<u32> = 50..=20_000;

/// The transition and duration used when switching to a scene, instead of the current ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SceneTransition {
    pub id: TransitionId,
    #[serde(default = "default_duration")]
    pub duration_ms: u32,
}

impl SceneTransition {
    pub fn new(id: TransitionId) -> Self {
        Self {
            id,
            duration_ms: DEFAULT_TRANSITION_MS,
        }
    }
}

fn default_duration() -> u32 {
    DEFAULT_TRANSITION_MS
}

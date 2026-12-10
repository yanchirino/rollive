use serde::{Deserialize, Serialize};

use crate::transition_kind::TransitionKind;

/// What plays when an item is shown or hidden.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ItemTransition {
    pub kind: TransitionKind,
    pub duration_ms: u32,
}

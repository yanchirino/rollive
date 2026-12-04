use rollive_scene::{TransitionId, TransitionKind};
use serde::{Deserialize, Serialize};

/// One named transition of a setup; an empty name shows the kind's own name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Transition {
    pub id: TransitionId,
    #[serde(default)]
    pub name: String,
    pub kind: TransitionKind,
}

impl Transition {
    pub fn new(name: &str, kind: TransitionKind) -> Self {
        Self {
            id: TransitionId::new(),
            name: name.into(),
            kind,
        }
    }
}

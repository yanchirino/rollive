use serde::{Deserialize, Serialize};

use crate::projector_kind::ProjectorKind;
use crate::projector_placement::ProjectorPlacement;

/// An open projector, saved with the setup so it opens again when the setup is activated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Projector {
    pub kind: ProjectorKind,
    pub placement: ProjectorPlacement,
}

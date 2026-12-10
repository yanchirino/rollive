use rollive_scene::{SceneId, SourceId};
use serde::{Deserialize, Serialize};

/// What a projector shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ProjectorKind {
    Preview,
    Program,
    Scene { scene: SceneId },
    Source { source: SourceId },
    Multiview,
}

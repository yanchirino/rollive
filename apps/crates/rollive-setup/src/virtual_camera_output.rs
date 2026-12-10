use rollive_scene::{SceneId, SourceId};
use serde::{Deserialize, Serialize};

/// What the virtual camera publishes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", content = "id", rename_all = "camelCase")]
pub enum VirtualCameraOutput {
    #[default]
    Program,
    Preview,
    Scene(SceneId),
    Source(SourceId),
}

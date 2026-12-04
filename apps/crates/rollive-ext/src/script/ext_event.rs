use rollive_scene::SceneId;
use serde::{Deserialize, Serialize};

/// What scripts can react to; delivered to `on_event` as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ExtEvent {
    SceneChanged { scene: SceneId, name: String },
    RecordingStarted,
    RecordingStopped,
    StreamingStarted,
    StreamingStopped,
}

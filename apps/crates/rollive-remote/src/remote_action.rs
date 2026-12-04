use rollive_scene::{SceneId, SourceId};
use serde::{Deserialize, Serialize};

/// What an authenticated client may ask the studio to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RemoteAction {
    SetProgram { scene: SceneId },
    SetPreview { scene: SceneId },
    Transition,
    StartRecording,
    StopRecording,
    StartStreaming,
    StopStreaming,
    SetMuted { source: SourceId, muted: bool },
}

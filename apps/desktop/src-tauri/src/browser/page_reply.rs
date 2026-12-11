use rollive_remote::{RemoteAction, RemoteState};
use serde_json::{Value, json};

use super::page_call::PageCall;

/// What the studio does for a page call: answer from its state, or act and answer whether it
/// could.
#[derive(Debug, Clone, PartialEq)]
pub enum PageReply {
    Answer(Value),
    Act(RemoteAction),
}

impl PageReply {
    pub fn to(call: &PageCall, state: &RemoteState) -> Self {
        let scene_name = |id| {
            state
                .scenes
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.clone())
        };
        match call {
            PageCall::GetStatus => Self::Answer(json!({
                "recording": state.recording,
                "streaming": state.streaming,
            })),
            PageCall::GetCurrentScene => Self::Answer(
                state
                    .program
                    .and_then(scene_name)
                    .map_or(Value::Null, |name| json!({ "name": name })),
            ),
            PageCall::GetScenes => Self::Answer(json!(
                state
                    .scenes
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
            )),
            PageCall::SetCurrentScene { name } => state
                .scenes
                .iter()
                .find(|s| s.name == *name)
                .map_or(Self::Answer(Value::Bool(false)), |s| {
                    Self::Act(RemoteAction::SetProgram { scene: s.id })
                }),
            PageCall::StartRecording => Self::Act(RemoteAction::StartRecording),
            PageCall::StopRecording => Self::Act(RemoteAction::StopRecording),
            PageCall::StartStreaming => Self::Act(RemoteAction::StartStreaming),
            PageCall::StopStreaming => Self::Act(RemoteAction::StopStreaming),
            PageCall::OverlayReady => Self::Answer(Value::Null),
        }
    }
}

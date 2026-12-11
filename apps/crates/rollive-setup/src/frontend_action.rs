use serde::{Deserialize, Serialize};

/// App-wide actions a hotkey can run. Start/stop halves form pairs: sharing one combination,
/// a press runs whichever half applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum FrontendAction {
    StartStreaming,
    StopStreaming,
    /// Stops at once, dropping what the stream delay still holds.
    ForceStopStreaming,
    StartRecording,
    StopRecording,
    PauseRecording,
    UnpauseRecording,
    /// Closes the recording file at the next keyframe and continues in a new one.
    SplitFile,
    AddChapterMarker,
    StartReplayBuffer,
    StopReplayBuffer,
    SaveReplay,
    StartVirtualCamera,
    StopVirtualCamera,
    EnablePreview,
    DisablePreview,
    EnableStudioMode,
    DisableStudioMode,
    Transition,
    /// Takes the featured chat message off screen and empties its queue.
    ClearFeatured,
    /// Shows the next featured chat message in the queue.
    SkipFeatured,
}

impl FrontendAction {
    /// The other half of a start/stop pair.
    pub fn pair(self) -> Option<Self> {
        let pairs = [
            (Self::StartStreaming, Self::StopStreaming),
            (Self::StartRecording, Self::StopRecording),
            (Self::PauseRecording, Self::UnpauseRecording),
            (Self::StartReplayBuffer, Self::StopReplayBuffer),
            (Self::StartVirtualCamera, Self::StopVirtualCamera),
            (Self::EnablePreview, Self::DisablePreview),
            (Self::EnableStudioMode, Self::DisableStudioMode),
        ];
        pairs.iter().find_map(|(a, b)| match self {
            x if x == *a => Some(*b),
            x if x == *b => Some(*a),
            _ => None,
        })
    }
}

use rollive_scene::PagePermission;
use serde::Deserialize;

/// A request a page sends through its script bridge, named as the page calls it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "call",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PageCall {
    GetStatus,
    GetCurrentScene,
    GetScenes,
    SetCurrentScene { name: String },
    StartRecording,
    StopRecording,
    StartStreaming,
    StopStreaming,
}

/// One bridge method: its name, the argument it takes, if any, and the call it makes.
pub type PageMethod = (&'static str, Option<&'static str>, PageCall);

/// Every bridge method the page script may expose; each unlocks with its call's level.
pub const PAGE_METHODS: [PageMethod; 8] = [
    ("getStatus", None, PageCall::GetStatus),
    ("getCurrentScene", None, PageCall::GetCurrentScene),
    ("getScenes", None, PageCall::GetScenes),
    (
        "setCurrentScene",
        Some("name"),
        PageCall::SetCurrentScene {
            name: String::new(),
        },
    ),
    ("startRecording", None, PageCall::StartRecording),
    ("stopRecording", None, PageCall::StopRecording),
    ("startStreaming", None, PageCall::StartStreaming),
    ("stopStreaming", None, PageCall::StopStreaming),
];

impl PageCall {
    /// The lowest level a page needs for this call to run.
    pub fn required(&self) -> PagePermission {
        match self {
            Self::GetStatus => PagePermission::ReadStatus,
            Self::GetCurrentScene | Self::GetScenes => PagePermission::ReadUser,
            Self::SetCurrentScene { .. } => PagePermission::Basic,
            Self::StartRecording
            | Self::StopRecording
            | Self::StartStreaming
            | Self::StopStreaming => PagePermission::Advanced,
        }
    }
}

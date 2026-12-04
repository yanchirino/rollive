use rollive_scene::SceneId;
use serde::{Deserialize, Serialize};

use crate::remote_scene::RemoteScene;
use crate::remote_source::RemoteSource;

/// Everything a remote control panel shows.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteState {
    pub scenes: Vec<RemoteScene>,
    pub audio: Vec<RemoteSource>,
    pub program: Option<SceneId>,
    pub preview: Option<SceneId>,
    pub recording: bool,
    pub streaming: bool,
}

use rollive_scene::SceneKind;
use serde::{Deserialize, Serialize};

use crate::setup::Setup;
use crate::setup_kind::SetupKind;
use crate::video::VideoSettings;

/// What the setup list shows without loading a setup into the session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SetupSummary {
    pub name: String,
    pub kind: SetupKind,
    pub scenes: usize,
    pub sources: usize,
    pub video: VideoSettings,
    pub vertical: bool,
}

impl From<&Setup> for SetupSummary {
    fn from(setup: &Setup) -> Self {
        Self {
            name: setup.name.clone(),
            kind: setup.kind,
            scenes: setup
                .scenes
                .scenes
                .iter()
                .filter(|scene| scene.kind == SceneKind::Scene)
                .count(),
            sources: setup.scenes.sources.len(),
            video: setup.video,
            vertical: setup.scenes.vertical.is_some(),
        }
    }
}

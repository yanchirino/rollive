use rollive_scene::{SceneCollection, TransitionId, TransitionKind};
use serde::{Deserialize, Serialize};

use crate::audio_settings::AudioSettings;
use crate::broadcast_info::BroadcastInfo;
use crate::destination::Destination;
use crate::error::{Result, SetupError};
use crate::guest_settings::GuestSettings;
use crate::hotkey::{Hotkey, default_hotkeys};
use crate::hotkey_target::HotkeyTarget;
use crate::projector::Projector;
use crate::projector_kind::ProjectorKind;
use crate::recording::RecordingSettings;
use crate::setup_kind::SetupKind;
use crate::stream::StreamSettings;
use crate::transitions::Transitions;
use crate::video::{OutputCanvas, VideoSettings};
use crate::virtual_camera_output::VirtualCameraOutput;

pub(crate) const CURRENT_VERSION: u32 = crate::migrations::LATEST;

/// Everything a use case needs, saved as one `.rollive` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Setup {
    pub version: u32,
    pub name: String,
    #[serde(default)]
    pub kind: SetupKind,
    pub scenes: SceneCollection,
    #[serde(default)]
    pub video: VideoSettings,
    #[serde(default)]
    pub audio: AudioSettings,
    #[serde(default)]
    pub recording: RecordingSettings,
    #[serde(default)]
    pub stream: StreamSettings,
    /// App-wide destinations this setup streams to.
    #[serde(default)]
    pub destinations: Vec<uuid::Uuid>,
    /// Destinations that get the vertical canvas while the setup has one.
    #[serde(
        default,
        rename = "verticalDestinations",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub vertical_destinations: Vec<uuid::Uuid>,
    /// Destinations an older file carried itself, until they join the app-wide list.
    #[serde(
        default,
        rename = "importedDestinations",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub imported_destinations: Vec<Destination>,
    #[serde(default)]
    pub broadcast: BroadcastInfo,
    #[serde(default)]
    pub transitions: Transitions,
    #[serde(default = "default_hotkeys")]
    pub hotkeys: Vec<Hotkey>,
    #[serde(default, rename = "virtualCamera")]
    pub virtual_camera: VirtualCameraOutput,
    #[serde(default)]
    pub projectors: Vec<Projector>,
    #[serde(default)]
    pub guests: GuestSettings,
}

impl Setup {
    pub fn new(name: &str, kind: SetupKind, first_scene: &str) -> Self {
        Self {
            version: CURRENT_VERSION,
            name: name.into(),
            kind,
            scenes: SceneCollection::new(first_scene),
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            recording: RecordingSettings::default(),
            stream: StreamSettings::default(),
            destinations: Vec::new(),
            vertical_destinations: Vec::new(),
            imported_destinations: Vec::new(),
            broadcast: BroadcastInfo::default(),
            transitions: Transitions::default(),
            hotkeys: default_hotkeys(),
            virtual_camera: VirtualCameraOutput::default(),
            projectors: Vec::new(),
            guests: GuestSettings::default(),
        }
    }

    /// The app-wide destinations this setup streams to, in their app-wide order.
    pub fn streamed(&self, all: &[Destination]) -> Vec<Destination> {
        all.iter()
            .filter(|d| self.destinations.contains(&d.id))
            .cloned()
            .collect()
    }

    /// The canvas a destination streams.
    pub fn canvas_of(&self, destination: uuid::Uuid) -> OutputCanvas {
        if self.scenes.vertical.is_some() && self.vertical_destinations.contains(&destination) {
            OutputCanvas::Vertical
        } else {
            OutputCanvas::Main
        }
    }

    /// The pixel size `canvas` is composed at.
    pub fn canvas_size(&self, canvas: OutputCanvas) -> (u32, u32) {
        match (canvas, &self.scenes.vertical) {
            (OutputCanvas::Vertical, Some(vertical)) => vertical.size(),
            _ => self.video.base(),
        }
    }

    /// The pixel size outputs of `canvas` have; the vertical one goes out as it is.
    pub fn output_size(&self, canvas: OutputCanvas) -> (u32, u32) {
        match (canvas, &self.scenes.vertical) {
            (OutputCanvas::Vertical, Some(vertical)) => vertical.size(),
            _ => self.video.output(),
        }
    }

    /// Removes a named transition while preserving the quick actions and scene overrides that
    /// used it by pointing them at the Fade fallback.
    pub fn remove_transition(&mut self, id: TransitionId) -> Result<()> {
        let fade = self
            .transitions
            .built_in(&TransitionKind::Fade)
            .map(|transition| transition.id)
            .ok_or(SetupError::TransitionNotFound)?;
        self.transitions.remove(id)?;
        for scene in &mut self.scenes.scenes {
            if let Some(override_) = &mut scene.transition
                && override_.id == id
            {
                override_.id = fade;
            }
        }
        Ok(())
    }

    /// Drops what points at something that no longer exists: hotkeys of removed scenes,
    /// sources, items and quick transitions, scene overrides of removed transitions, and
    /// projectors of removed scenes and sources.
    pub fn prune(&mut self) {
        let scenes = &self.scenes;
        let transitions = &self.transitions;
        self.hotkeys.retain(|hotkey| match hotkey.target {
            HotkeyTarget::Frontend { .. } => true,
            HotkeyTarget::Scene { scene } => scenes.scene(scene).is_ok(),
            HotkeyTarget::Source { source, .. } => scenes.source(source).is_ok(),
            HotkeyTarget::Item { scene, item, .. } => scenes.item(scene, item).is_ok(),
            HotkeyTarget::QuickTransition { quick } => transitions.quick(quick).is_some(),
        });
        self.projectors.retain(|projector| match projector.kind {
            ProjectorKind::Scene { scene } => scenes.scene(scene).is_ok(),
            ProjectorKind::Source { source } => scenes.source(source).is_ok(),
            ProjectorKind::Preview | ProjectorKind::Program | ProjectorKind::Multiview => true,
        });
        for scene in &mut self.scenes.scenes {
            if scene
                .transition
                .is_some_and(|t| self.transitions.get(t.id).is_none())
            {
                scene.transition = None;
            }
        }
    }
}

use rollive_remote::{RemoteScene, RemoteSource, RemoteState};
use rollive_scene::{SceneKind, SourceKind};
use rollive_setup::Setup;

/// What remote panels see of the active setup and the outputs.
pub fn remote_state(setup: Option<&Setup>, recording: bool, streaming: bool) -> RemoteState {
    let Some(setup) = setup else {
        return RemoteState {
            recording,
            streaming,
            ..RemoteState::default()
        };
    };
    let scenes = &setup.scenes;
    RemoteState {
        scenes: scenes
            .scenes
            .iter()
            .filter(|s| s.kind != SceneKind::Vertical)
            .map(|s| RemoteScene {
                id: s.id,
                name: s.name.clone(),
            })
            .collect(),
        audio: scenes
            .sources
            .iter()
            .filter(|s| {
                matches!(
                    s.kind,
                    SourceKind::AudioInput { .. } | SourceKind::AudioOutput { .. }
                )
            })
            .map(|s| RemoteSource {
                id: s.id,
                name: s.name.clone(),
                muted: setup.audio.source(s.id).muted,
            })
            .collect(),
        program: Some(scenes.program),
        preview: scenes.preview,
        recording,
        streaming,
    }
}

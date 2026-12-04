#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::path::PathBuf;
use std::sync::Mutex;

use rollive_scene::{SceneCommand, SourceId, TransitionId, TransitionKind};

use crate::encoding::commands::video_encoders;
use crate::preview::PreviewHandle;
use crate::shared::{AppEvent, lock};
use crate::transition::unreadable_stingers;
use rollive_setup::{
    AppPrefs, AudioOptions, BroadcastInfo, HistoryState, Hotkey, QuickTransition,
    QuickTransitionId, RecordingSettings, Setup, SetupKind, SetupSummary, SourceAudio,
    StreamSettings, TRACK_COUNT, VideoSettings, preferred_encoder,
};
use tauri::{AppHandle, Emitter, Manager, State};

use super::error::Result;
use super::service::SetupService;
use crate::logs::LogHandle;

pub type SetupState = Mutex<SetupService>;

#[tauri::command(async)]
pub fn list_setups(state: State<'_, SetupState>) -> Result<Vec<SetupSummary>> {
    lock(&state).list()
}

#[tauri::command(async)]
pub fn active_setup(state: State<'_, SetupState>) -> Option<Setup> {
    lock(&state).active().cloned()
}

#[tauri::command(async)]
pub fn app_prefs(state: State<'_, SetupState>) -> AppPrefs {
    lock(&state).prefs().clone()
}

#[tauri::command(async)]
pub fn set_app_prefs(
    app: tauri::AppHandle,
    state: State<'_, SetupState>,
    logs: State<'_, LogHandle>,
    prefs: AppPrefs,
) -> Result<()> {
    logs.set_level(prefs.log_level);
    let remote = prefs.remote;
    lock(&state).set_prefs(prefs)?;
    crate::remote::configure(&app, remote);
    Ok(())
}

#[tauri::command(async)]
pub fn create_setup(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    name: String,
    kind: SetupKind,
    first_scene: String,
) -> Result<Setup> {
    let encoder = preferred_encoder(&video_encoders());
    let setup = {
        let mut service = lock(&state);
        service.create(&name, kind, &first_scene)?;
        service.configure(|setup| {
            setup.stream.encoder = setup.stream.encoder.switched_to(encoder);
            setup.recording.encoder = setup.recording.encoder.switched_to(encoder);
        })?
    };
    crate::projector::reopen(&app);
    refresh_stingers(&app, &preview, &setup);
    Ok(setup)
}

#[tauri::command(async)]
pub fn duplicate_setup(
    state: State<'_, SetupState>,
    name: String,
    copy_name: String,
) -> Result<Setup> {
    lock(&state).duplicate(&name, &copy_name)
}

#[tauri::command(async)]
pub fn rename_setup(state: State<'_, SetupState>, from: String, to: String) -> Result<Setup> {
    lock(&state).rename(&from, &to)
}

#[tauri::command(async)]
pub fn delete_setup(state: State<'_, SetupState>, name: String) -> Result<()> {
    lock(&state).delete(&name)
}

#[tauri::command(async)]
pub fn import_setup(state: State<'_, SetupState>, file: PathBuf) -> Result<Setup> {
    lock(&state).import(&file)
}

#[tauri::command(async)]
pub fn export_setup(state: State<'_, SetupState>, name: String, file: PathBuf) -> Result<()> {
    lock(&state).export(&name, &file)
}

#[tauri::command(async)]
pub fn activate_setup(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    name: String,
) -> Result<Setup> {
    tracing::info!(setup = %name, "setup activated");
    let setup = lock(&state).activate(&name)?;
    app.state::<crate::guests::GuestHub>()
        .set_studio(&setup.name);
    crate::projector::reopen(&app);
    refresh_stingers(&app, &preview, &setup);
    Ok(setup)
}

/// Checks every stinger's file again and tells the webview when the unreadable ones changed.
fn refresh_stingers(app: &AppHandle, preview: &PreviewHandle, setup: &Setup) {
    if preview
        .transition()
        .set_unreadable(unreadable_stingers(&setup.transitions))
    {
        let _ = app.emit(
            AppEvent::StingerState.name(),
            preview.transition().unreadable(),
        );
    }
}

/// Stingers whose file is missing or unreadable.
#[tauri::command]
pub fn unreadable_transitions(preview: State<'_, PreviewHandle>) -> Vec<TransitionId> {
    preview.transition().unreadable()
}

#[tauri::command]
pub fn apply_scene_command(
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    command: SceneCommand,
) -> Result<Setup> {
    tracing::debug!(?command, "scene command");
    lock(&state).apply_during(command, preview.transition().transitioning())
}

#[tauri::command(async)]
pub fn history_state(state: State<'_, SetupState>) -> HistoryState {
    let service = lock(&state);
    HistoryState {
        can_undo: service.can_undo(),
        can_redo: service.can_redo(),
    }
}

#[tauri::command]
pub fn undo(state: State<'_, SetupState>) -> Result<Setup> {
    lock(&state).undo()
}

#[tauri::command]
pub fn redo(state: State<'_, SetupState>) -> Result<Setup> {
    lock(&state).redo()
}

#[tauri::command]
pub fn set_setup_kind(state: State<'_, SetupState>, kind: SetupKind) -> Result<Setup> {
    lock(&state).set_kind(kind)
}

#[tauri::command]
pub fn set_broadcast(state: State<'_, SetupState>, broadcast: BroadcastInfo) -> Result<Setup> {
    lock(&state).set_broadcast(broadcast)
}

/// Edits the transition list and tells the webview which stingers cannot be read.
fn edit_transitions(
    app: &AppHandle,
    state: &State<'_, SetupState>,
    preview: &PreviewHandle,
    change: impl FnOnce(&mut Setup) -> rollive_setup::Result<()>,
) -> Result<Setup> {
    let setup = lock(state).try_configure(change)?;
    refresh_stingers(app, preview, &setup);
    Ok(setup)
}

#[tauri::command]
pub fn add_transition(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    name: String,
    kind: TransitionKind,
) -> Result<Setup> {
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.add(&name, kind).map(|_| ())
    })
}

#[tauri::command]
pub fn rename_transition(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    id: TransitionId,
    name: String,
) -> Result<Setup> {
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.rename(id, &name)
    })
}

/// Replaces a transition's settings; cut and fade have none.
#[tauri::command]
pub fn configure_transition(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    id: TransitionId,
    kind: TransitionKind,
) -> Result<Setup> {
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.configure(id, kind)
    })
}

/// Removes a transition with its quick transitions, hotkeys and scene overrides.
#[tauri::command]
pub fn remove_transition(
    app: AppHandle,
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    id: TransitionId,
) -> Result<Setup> {
    edit_transitions(&app, &state, &preview, |setup| setup.transitions.remove(id))
}

#[tauri::command]
pub fn set_current_transition(state: State<'_, SetupState>, id: TransitionId) -> Result<Setup> {
    lock(&state).try_configure(|setup| setup.transitions.set_current(id))
}

/// The current transition's duration, within 50–20000 ms.
#[tauri::command]
pub fn set_transition_duration(state: State<'_, SetupState>, ms: u32) -> Result<Setup> {
    lock(&state).try_configure(|setup| setup.transitions.set_duration(ms))
}

#[tauri::command]
pub fn add_quick_transition(
    state: State<'_, SetupState>,
    transition: TransitionId,
    duration_ms: u32,
) -> Result<Setup> {
    lock(&state).try_configure(|setup| {
        setup
            .transitions
            .add_quick(transition, duration_ms)
            .map(|_| ())
    })
}

#[tauri::command]
pub fn update_quick_transition(
    state: State<'_, SetupState>,
    quick: QuickTransition,
) -> Result<Setup> {
    lock(&state).try_configure(|setup| setup.transitions.update_quick(quick))
}

#[tauri::command]
pub fn remove_quick_transition(
    state: State<'_, SetupState>,
    id: QuickTransitionId,
) -> Result<Setup> {
    lock(&state).try_configure(|setup| setup.transitions.remove_quick(id))
}

/// Runs a quick transition, as its studio-mode button or hotkey does.
#[tauri::command]
pub fn run_quick_transition(
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    id: QuickTransitionId,
) -> Result<Setup> {
    lock(&state).quick_transition(id, preview.transition())
}

/// Moves the T-bar to `position` of 1024 steps.
#[tauri::command]
pub fn move_tbar(
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    position: u32,
) -> Result<Setup> {
    lock(&state).move_tbar(position, preview.transition())
}

/// Lets go of the T-bar at `position` of 1024 steps.
#[tauri::command]
pub fn release_tbar(
    state: State<'_, SetupState>,
    preview: State<'_, PreviewHandle>,
    position: u32,
) -> Result<Setup> {
    lock(&state).release_tbar(position, preview.transition())
}

/// Remembers studio mode so the app opens with it as it was left.
#[tauri::command]
pub fn set_studio_mode(state: State<'_, SetupState>, enabled: bool) -> Result<()> {
    lock(&state).set_studio_mode(enabled)
}

/// Canvas, recording, streaming and audio options, saved together from the Settings window.
#[tauri::command]
pub fn set_output(
    state: State<'_, SetupState>,
    video: VideoSettings,
    recording: RecordingSettings,
    stream: StreamSettings,
    audio: AudioOptions,
) -> Result<Setup> {
    lock(&state).configure(|setup| {
        setup.video = video;
        setup.recording = recording;
        setup.stream = stream;
        setup.audio.options = audio;
    })
}

#[tauri::command]
pub fn default_hotkeys() -> Vec<Hotkey> {
    rollive_setup::default_hotkeys()
}

#[tauri::command]
pub fn set_hotkeys(state: State<'_, SetupState>, hotkeys: Vec<Hotkey>) -> Result<Setup> {
    lock(&state).configure(|setup| setup.hotkeys = hotkeys)
}

#[tauri::command]
pub fn set_track_names(
    state: State<'_, SetupState>,
    names: [String; TRACK_COUNT],
) -> Result<Setup> {
    lock(&state).set_track_names(names)
}

#[tauri::command]
pub fn set_source_audio(
    state: State<'_, SetupState>,
    source: SourceId,
    audio: SourceAudio,
) -> Result<Setup> {
    lock(&state).set_source_audio(source, audio)
}

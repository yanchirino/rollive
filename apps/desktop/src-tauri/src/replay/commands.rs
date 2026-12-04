#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use chrono::Local;
use tauri::{AppHandle, State};

use super::handle::ReplayHandle;
use super::replay_name::replay_name;
use super::target::replay_target;

const REPLAY_OFF: &str = "replay buffer is off in this setup";
use crate::recording::{Naming, active_recordings_dir};
use crate::setups::commands::SetupState;
use crate::shared::lock;

#[tauri::command(async)]
pub fn save_replay(
    app: AppHandle,
    setups: State<'_, SetupState>,
    replay: State<'_, ReplayHandle>,
) -> Result<String, String> {
    let (setup, dir) = {
        let service = lock(&setups);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        let dir = active_recordings_dir(&app, &service).map_err(|e| e.to_string())?;
        (setup, dir)
    };
    let recording = &setup.recording;
    let name = replay_name(
        &recording.replay.prefix,
        &Naming::of(&setup).at(&Local::now()),
        &recording.replay.suffix,
        recording.allow_spaces,
    );
    let path = replay.save(&dir, &name, recording.container, recording.allow_spaces)?;
    tracing::info!(path = %path.display(), "replay saved");
    Ok(path.to_string_lossy().into_owned())
}

/// Lets the replay buffer run again after it was stopped; the setup must have it enabled.
#[tauri::command(async)]
pub fn start_replay_buffer(
    setups: State<'_, SetupState>,
    replay: State<'_, ReplayHandle>,
) -> Result<(), String> {
    let enabled = lock(&setups)
        .active()
        .is_some_and(|s| replay_target(s).is_some());
    if !enabled {
        return Err(REPLAY_OFF.into());
    }
    replay.start();
    Ok(())
}

/// Stops the replay buffer, dropping what it held, until it is started again.
#[tauri::command(async)]
pub fn stop_replay_buffer(replay: State<'_, ReplayHandle>) {
    replay.stop();
}

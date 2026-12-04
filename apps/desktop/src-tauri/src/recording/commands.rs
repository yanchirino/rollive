#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use tauri::{AppHandle, Emitter, State};

use rollive_output::EncoderPool;

use super::active_recordings_dir::active_recordings_dir;
use super::handle::RecordingHandle;
use super::status::RecordingStatus;
use super::target::recording_job;
use crate::guests::sync_on_air;
use crate::setups::commands::SetupState;
use crate::shared::{AppEvent, lock};

fn publish(app: &AppHandle, status: &RecordingStatus) {
    let _ = app.emit(AppEvent::RecordingStatus.name(), status);
    sync_on_air(app);
}

#[tauri::command(async)]
pub fn start_recording(
    app: AppHandle,
    setups: State<'_, SetupState>,
    recording: State<'_, RecordingHandle>,
    pool: State<'_, EncoderPool>,
) -> Result<RecordingStatus, String> {
    let (setup, dir) = {
        let service = lock(&setups);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        let dir = active_recordings_dir(&app, &service).map_err(|e| e.to_string())?;
        (setup, dir)
    };
    let job = recording_job(&setup, &dir);
    let status = recording
        .start(&pool, job)
        .inspect_err(|e| tracing::error!(error = %e, "recording failed to start"))
        .map_err(|e| e.to_string())?;
    tracing::info!(setup = %setup.name, iso = setup.recording.iso, "recording started");
    publish(&app, &status);
    Ok(status)
}

#[tauri::command(async)]
pub fn stop_recording(
    app: AppHandle,
    recording: State<'_, RecordingHandle>,
) -> Result<RecordingStatus, String> {
    let (status, _) = recording
        .stop()
        .inspect_err(|e| tracing::error!(error = %e, "recording failed to stop"))
        .map_err(|e| e.to_string())?;
    tracing::info!("recording stopped");
    publish(&app, &status);
    Ok(status)
}

#[tauri::command(async)]
pub fn recording_status(recording: State<'_, RecordingHandle>) -> RecordingStatus {
    recording.status()
}

#[tauri::command(async)]
pub fn set_recording_paused(
    app: AppHandle,
    recording: State<'_, RecordingHandle>,
    paused: bool,
) -> RecordingStatus {
    let status = recording.set_paused(paused);
    publish(&app, &status);
    status
}

#[tauri::command(async)]
pub fn add_marker(recording: State<'_, RecordingHandle>, title: String) {
    recording.mark(title);
}

#[tauri::command(async)]
pub fn split_recording(recording: State<'_, RecordingHandle>) {
    recording.split();
}

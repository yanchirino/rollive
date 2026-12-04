use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use super::target::{default_recordings_dir, recordings_dir};
use crate::setups::SetupService;

/// Where the active setup records, or the default folder when no setup is active.
pub fn active_recordings_dir(app: &AppHandle, setups: &SetupService) -> tauri::Result<PathBuf> {
    let movies = app.path().video_dir()?;
    Ok(setups.active().map_or_else(
        || default_recordings_dir(&movies),
        |setup| recordings_dir(setup, &movies),
    ))
}

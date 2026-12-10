use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::recording::active_recordings_dir;
use crate::setups::support::SetupState;
use crate::shared::lock;

pub(crate) const THUMBNAILS_DIR: &str = "thumbnails";

pub(crate) fn folder(app: &AppHandle, setups: &State<'_, SetupState>) -> Result<PathBuf, String> {
    active_recordings_dir(app, &lock(setups)).map_err(|e| e.to_string())
}

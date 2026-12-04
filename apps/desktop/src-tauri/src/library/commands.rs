#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::fs;
use std::path::{Path, PathBuf};

use rollive_media::Frame;
use rollive_output::{RecordingInfo, scan, thumbnail};
use tauri::{AppHandle, Manager, State};

use super::copy_recording::copy_recording;
use super::recording_deletion::RecordingDeletion;
use super::storage::{StorageInfo, folder_storage};
use super::thumbnails::{THUMBNAIL_WIDTH, thumbnail_path};
use crate::recording::active_recordings_dir;
use crate::setups::commands::SetupState;
use crate::shared::lock;

const THUMBNAILS_DIR: &str = "thumbnails";

fn folder(app: &AppHandle, setups: &State<'_, SetupState>) -> Result<PathBuf, String> {
    active_recordings_dir(app, &lock(setups)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_recordings(
    app: AppHandle,
    setups: State<'_, SetupState>,
) -> Result<Vec<RecordingInfo>, String> {
    scan(&folder(&app, &setups)?).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn recordings_storage(
    app: AppHandle,
    setups: State<'_, SetupState>,
) -> Result<StorageInfo, String> {
    folder_storage(&folder(&app, &setups)?).map_err(|e| e.to_string())
}

/// PNG path of the recording's first frame, generated once and cached.
#[tauri::command(async)]
pub fn recording_thumbnail(
    app: AppHandle,
    path: String,
    modified_ms: i64,
) -> Result<String, String> {
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join(THUMBNAILS_DIR);
    let target = thumbnail_path(&cache, &path, modified_ms);
    if !target.exists() {
        let (width, height, rgba) =
            thumbnail(Path::new(&path), THUMBNAIL_WIDTH).map_err(|e| e.to_string())?;
        let png = rollive_content::encode_png(&Frame {
            width,
            height,
            rgba,
        })
        .map_err(|e| e.to_string())?;
        fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        fs::write(&target, png).map_err(|e| e.to_string())?;
    }
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command(async)]
pub fn export_recording(path: String, destination: String) -> Result<(), String> {
    copy_recording(Path::new(&path), Path::new(&destination)).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn delete_recording(info: RecordingDeletion) -> Result<(), String> {
    match info.folder {
        Some(folder) => fs::remove_dir_all(folder),
        None => fs::remove_file(info.path),
    }
    .map_err(|e| e.to_string())
}

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::log_handle::LogHandle;

#[tauri::command]
pub fn open_logs(app: AppHandle, logs: State<'_, LogHandle>) -> Result<(), String> {
    app.opener()
        .open_path(logs.dir().to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

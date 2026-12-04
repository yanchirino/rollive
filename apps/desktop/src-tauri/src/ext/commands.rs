#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::path::PathBuf;
use std::sync::Arc;

use rollive_ext::Manifest;
use rollive_remote::Handler;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::ext_catalog::ExtCatalog;
use super::hub::ExtHub;
use crate::remote::run_action;

#[tauri::command]
pub fn plugins(hub: State<'_, ExtHub>) -> Vec<String> {
    hub.names()
}

/// Loads the plugins folder again, picking up added or removed scripts.
#[tauri::command]
pub fn reload_plugins(app: AppHandle, hub: State<'_, ExtHub>) -> Result<Vec<String>, String> {
    let actions = app.clone();
    let requester: Handler = Arc::new(move |action| run_action(&actions, action));
    hub.reload(&requester).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_plugins(app: AppHandle, hub: State<'_, ExtHub>) -> Result<(), String> {
    app.opener()
        .open_path(hub.dir().to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn extensions(catalog: State<'_, ExtCatalog>) -> Vec<Manifest> {
    catalog.manifests()
}

#[tauri::command]
pub fn install_extension(
    catalog: State<'_, ExtCatalog>,
    path: PathBuf,
) -> Result<Manifest, String> {
    catalog.install(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_extension(catalog: State<'_, ExtCatalog>, id: String) -> Result<(), String> {
    catalog.remove(&id).map_err(|e| e.to_string())
}

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_setup::{Setup, VirtualCameraOutput};
use tauri::State;
use tauri_plugin_opener::OpenerExt;

use super::facts::facts;
use super::handle::VirtualCameraHandle;
use super::virtual_camera_state::VirtualCameraState;
use super::virtual_camera_status::VirtualCameraStatus;
use crate::setups::commands::SetupState;
use crate::shared::lock;

/// The System Settings pane where camera extensions are approved.
const EXTENSION_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.LoginItems-Settings.extension";

fn output(setups: &SetupState) -> VirtualCameraOutput {
    lock(setups)
        .active()
        .map_or_else(VirtualCameraOutput::default, |s| s.virtual_camera)
}

#[tauri::command]
pub fn virtual_camera_status(
    camera: State<'_, VirtualCameraHandle>,
    setups: State<'_, SetupState>,
) -> VirtualCameraStatus {
    VirtualCameraStatus::of(facts(camera.is_on()), output(&setups))
}

/// Turns the camera on once the extension is ready; otherwise the status says what is missing.
#[tauri::command]
pub fn start_virtual_camera(
    camera: State<'_, VirtualCameraHandle>,
    setups: State<'_, SetupState>,
) -> VirtualCameraStatus {
    let ready =
        VirtualCameraStatus::of(facts(false), output(&setups)).state == VirtualCameraState::Ready;
    camera.set_on(ready);
    VirtualCameraStatus::of(facts(camera.is_on()), output(&setups))
}

#[tauri::command]
pub fn stop_virtual_camera(
    camera: State<'_, VirtualCameraHandle>,
    setups: State<'_, SetupState>,
) -> VirtualCameraStatus {
    camera.set_on(false);
    VirtualCameraStatus::of(facts(false), output(&setups))
}

#[tauri::command]
pub fn set_virtual_camera_output(
    setups: State<'_, SetupState>,
    output: VirtualCameraOutput,
) -> Result<Setup, crate::setups::ServiceError> {
    lock(&setups).configure(|setup| setup.virtual_camera = output)
}

#[tauri::command]
pub fn open_camera_extension_settings(app: tauri::AppHandle) -> Result<(), String> {
    app.opener()
        .open_url(EXTENSION_SETTINGS, None::<&str>)
        .map_err(|e| e.to_string())
}

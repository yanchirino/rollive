#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_capture::{
    ApplicationInfo, AudioDeviceInfo, CameraFormats, CameraInfo, DisplayInfo, WindowInfo,
};

#[tauri::command(async)]
pub fn list_displays() -> Result<Vec<DisplayInfo>, String> {
    rollive_capture::displays().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_windows(show_hidden: bool, show_empty_names: bool) -> Result<Vec<WindowInfo>, String> {
    rollive_capture::windows(show_hidden, show_empty_names).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_applications() -> Result<Vec<ApplicationInfo>, String> {
    rollive_capture::applications().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_cameras() -> Result<Vec<CameraInfo>, String> {
    rollive_capture::cameras().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn camera_formats(device_id: String) -> Result<CameraFormats, String> {
    rollive_capture::camera_formats(&device_id).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_audio_inputs() -> Result<Vec<AudioDeviceInfo>, String> {
    rollive_capture::audio_inputs().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn list_audio_outputs() -> Result<Vec<AudioDeviceInfo>, String> {
    rollive_capture::audio_outputs().map_err(|e| e.to_string())
}

/// Channel count of an audio device, recording (`output == false`) or playing.
#[tauri::command(async)]
pub fn audio_device_channels(device_id: String, output: bool) -> Result<u16, String> {
    let direction = if output {
        rollive_capture::AudioDirection::Output
    } else {
        rollive_capture::AudioDirection::Input
    };
    rollive_capture::device_channels(direction, &device_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_fonts() -> Vec<rollive_content::FontFamily> {
    tauri::async_runtime::spawn_blocking(rollive_content::system_font_families)
        .await
        .unwrap_or_default()
}

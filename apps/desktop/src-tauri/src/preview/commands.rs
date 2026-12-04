#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use crate::setups::commands::SetupState;
use crate::shared::lock;
use rollive_scene::{FilterType, SourceId};
use tauri::{State, WebviewWindow};

use super::layer::Layer;
use super::layout::PreviewLayout;
use super::preview_handle::PreviewHandle;
use super::source_size::SourceSize;

#[tauri::command]
pub fn set_preview_layers(
    window: WebviewWindow,
    state: State<'_, PreviewHandle>,
    layers: Vec<Layer>,
) {
    #[allow(clippy::cast_possible_truncation)]
    let scale = window.scale_factor().unwrap_or(1.0) as f32;
    state.set_layout(PreviewLayout::from_layers(&layers, scale));
}

/// Turns the main window's preview on or off.
#[tauri::command]
pub fn set_preview_enabled(state: State<'_, PreviewHandle>, enabled: bool) {
    state.set_preview_enabled(enabled);
}

#[tauri::command]
pub fn source_sizes(state: State<'_, PreviewHandle>) -> Vec<SourceSize> {
    state.source_sizes()
}

/// Reopens the capture behind `source` after the system stopped it.
#[tauri::command]
pub fn restart_capture(preview: State<'_, PreviewHandle>, source: SourceId) {
    preview.request_restart(source);
}

/// Sources whose capture the system stopped.
#[tauri::command]
pub fn stopped_captures(preview: State<'_, PreviewHandle>) -> Vec<SourceId> {
    preview.stopped()
}

/// Sources whose capture carries sound.
#[tauri::command]
pub fn capture_audio_sources(preview: State<'_, PreviewHandle>) -> Vec<SourceId> {
    preview.capture_audio_sources()
}

/// Filters the "add filter" menu offers on this machine and the active setup's canvas.
#[tauri::command]
pub fn available_filters(setups: State<'_, SetupState>) -> Vec<FilterType> {
    let wide = lock(&setups)
        .active()
        .is_some_and(|s| s.video.color.wide_canvas());
    FilterType::offered(rollive_render::nvidia_video_available(), wide)
}

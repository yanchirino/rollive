#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use tauri::{State, WebviewWindow};

use super::layer::Layer;
use super::layout::PreviewLayout;
use super::preview_handle::PreviewHandle;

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

#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_setup::{
    MonitorId, MultiviewCell, MultiviewLayout, Projector, ProjectorKind, ProjectorPlacement,
    WindowGeometry, multiview_cells,
};

use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use super::error::Result;
use super::multiview_click::multiview_click;
use super::multiview_look::MultiviewLook;
use super::projector_hub::ProjectorHub;
use super::tile_labels::TileLabels;
use super::windows;
use crate::preview::PreviewHandle;
use crate::setups::commands::SetupState;
use crate::shared::{AppEvent, lock};

/// Opens a projector of `kind`, full screen on `monitor` or in a window without one; returns
/// its window label.
#[tauri::command]
#[allow(
    clippy::unused_async,
    reason = "async commands run off the main thread, where building a window can deadlock"
)]
pub async fn open_projector(
    app: AppHandle,
    kind: ProjectorKind,
    monitor: Option<MonitorId>,
    window: Option<WindowGeometry>,
) -> Result<String> {
    let placement = match (monitor, window) {
        (Some(monitor), _) => ProjectorPlacement::Monitor(monitor),
        (None, Some(geometry)) => ProjectorPlacement::Window(geometry),
        (None, None) => ProjectorPlacement::Window(windows::DEFAULT_GEOMETRY),
    };
    windows::open(&app, &Projector { kind, placement })
}

#[tauri::command]
#[allow(
    clippy::unused_async,
    reason = "async commands run off the main thread, where closing a window can deadlock"
)]
pub async fn close_projector(app: AppHandle, label: String) -> Result<()> {
    windows::close(&app, &label)
}

#[tauri::command]
pub fn set_tile_labels(hub: State<'_, ProjectorHub>, labels: TileLabels) {
    hub.set_tile_labels(labels);
}

#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Vec<MonitorId> {
    windows::monitors(&app)
}

/// Where each cell of a multiview layout sits, as fractions of the multiview.
#[tauri::command]
pub fn multiview_layout_cells(layout: MultiviewLayout) -> Vec<MultiviewCell> {
    multiview_cells(layout)
}

/// A click on a projector window at `x`, `y` CSS pixels: on a multiview that switches by click,
/// it selects or takes the scene under it.
#[tauri::command]
#[allow(
    clippy::cast_possible_truncation,
    reason = "window coordinates are far below f32::MAX"
)]
pub fn projector_click(
    app: AppHandle,
    window: WebviewWindow,
    x: f64,
    y: f64,
    double: bool,
) -> Result<()> {
    let Some(view) = app
        .state::<ProjectorHub>()
        .views()
        .into_iter()
        .find(|v| v.label == window.label() && v.kind == ProjectorKind::Multiview)
    else {
        return Ok(());
    };
    let scale = window.scale_factor()?;
    let point = ((x * scale) as f32, (y * scale) as f32);
    let state = app.state::<SetupState>();
    let mut service = lock(&state);
    let look = MultiviewLook::from(service.prefs());
    let Some(command) = service
        .active()
        .and_then(|setup| multiview_click(setup, &look, view.size, point, double))
    else {
        return Ok(());
    };
    let transitioning = app.state::<PreviewHandle>().transition().transitioning();
    let setup = service.apply_during(command, transitioning)?;
    drop(service);
    let _ = app.emit(AppEvent::SetupChanged.name(), &setup);
    Ok(())
}

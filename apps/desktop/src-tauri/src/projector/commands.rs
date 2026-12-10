#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_setup::ProjectorKind;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use super::error::Result;
use super::multiview_click::multiview_click;
use super::multiview_look::MultiviewLook;
use super::projector_hub::ProjectorHub;
use crate::preview::PreviewHandle;
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};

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

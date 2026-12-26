use std::sync::Mutex;

use crate::preview::PreviewHandle;
use crate::shared::{AppEvent, lock};
use crate::transition::unreadable_stingers;
use rollive_setup::Setup;
use tauri::{AppHandle, Emitter, Manager, State};

use super::error::{Result, ServiceError};
use super::service::SetupService;
use crate::recording::RecordingHandle;
use crate::streaming::StreamingHandle;

pub type SetupState = Mutex<SetupService>;

/// Checks every stinger's file again and tells the webview when the unreadable ones changed.
pub(crate) fn refresh_stingers(app: &AppHandle, preview: &PreviewHandle, setup: &Setup) {
    if preview
        .transition()
        .set_unreadable(unreadable_stingers(&setup.transitions))
    {
        let _ = app.emit(
            AppEvent::StingerState.name(),
            preview.transition().unreadable(),
        );
    }
}

/// Edits the transition list and tells the webview which stingers cannot be read.
pub(crate) fn edit_transitions(
    app: &AppHandle,
    state: &State<'_, SetupState>,
    preview: &PreviewHandle,
    change: impl FnOnce(&mut Setup) -> rollive_setup::Result<()>,
) -> Result<Setup> {
    let setup = lock(state).try_configure(change)?;
    refresh_stingers(app, preview, &setup);
    Ok(setup)
}

/// Whether the vertical canvas has to stay as it is: a recording may be reading the one there is,
/// and while live the destinations' formats depend on having it or not.
pub(crate) fn vertical_locked(app: &AppHandle, exists: bool) -> bool {
    app.state::<StreamingHandle>().is_active()
        || (exists && app.state::<RecordingHandle>().is_active())
}

/// Steps through the history with `step`, and back with `back` if that added or took away
/// the vertical canvas while it is locked.
pub(crate) fn step_history(
    app: &AppHandle,
    step: fn(&mut SetupService) -> Result<Setup>,
    back: fn(&mut SetupService) -> Result<Setup>,
) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let mut service = lock(&state);
    let had = service
        .active()
        .is_some_and(|s| s.scenes.vertical.is_some());
    let setup = step(&mut service)?;
    if had != setup.scenes.vertical.is_some() && vertical_locked(app, had) {
        back(&mut service)?;
        return Err(ServiceError::VerticalOnAir);
    }
    Ok(setup)
}

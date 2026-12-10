use std::sync::Mutex;

use crate::preview::PreviewHandle;
use crate::shared::{AppEvent, lock};
use crate::transition::unreadable_stingers;
use rollive_setup::Setup;
use tauri::{AppHandle, Emitter, State};

use super::error::Result;
use super::service::SetupService;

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

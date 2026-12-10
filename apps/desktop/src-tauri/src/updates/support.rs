use tauri::{AppHandle, Manager};

use super::updater_key::{is_configured, updater_pubkey};
use crate::recording::RecordingHandle;
use crate::streaming::StreamingHandle;

pub(crate) const NOTHING_TO_INSTALL: &str = "no update to install";
pub(crate) const ON_AIR: &str = "an update cannot restart Rollive while streaming or recording";

pub(crate) fn configured(app: &AppHandle) -> bool {
    is_configured(updater_pubkey(app.config()))
}

pub(crate) fn on_air(app: &AppHandle) -> bool {
    app.state::<StreamingHandle>().is_active() || app.state::<RecordingHandle>().is_active()
}

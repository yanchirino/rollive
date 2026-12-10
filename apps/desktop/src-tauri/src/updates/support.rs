use tauri::AppHandle;

use super::updater_key::{is_configured, updater_pubkey};

pub(crate) const NOTHING_TO_INSTALL: &str = "no update to install";
pub(crate) const CANCELLED: &str = "update download cancelled";

pub(crate) fn configured(app: &AppHandle) -> bool {
    is_configured(updater_pubkey(app.config()))
}

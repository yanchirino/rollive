use tauri::{AppHandle, Emitter};

use super::status::RecordingStatus;
use crate::guests::sync_on_air;
use crate::shared::AppEvent;

pub(crate) fn publish(app: &AppHandle, status: &RecordingStatus) {
    let _ = app.emit(AppEvent::RecordingStatus.name(), status);
    sync_on_air(app);
}

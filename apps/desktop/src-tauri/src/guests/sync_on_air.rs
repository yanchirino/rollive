use rollive_guest::OnAir;
use tauri::{AppHandle, Manager};

use super::hub::GuestHub;
use crate::recording::RecordingHandle;
use crate::streaming::StreamingHandle;

/// Tells guests what the outputs are doing right now; call after any of them starts or stops.
pub fn sync_on_air(app: &AppHandle) {
    let on_air = OnAir {
        live: app.state::<StreamingHandle>().is_active(),
        recording: app.state::<RecordingHandle>().is_active(),
    };
    app.state::<GuestHub>().set_on_air(on_air);
}

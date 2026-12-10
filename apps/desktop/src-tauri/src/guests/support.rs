use rollive_guest::Room;
use tauri::{AppHandle, Emitter, Manager};

use super::guest_names::named_after_guests;
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};

pub(crate) const PAGE_DIR: &str = "guest-web";
pub(crate) const TLS_DIR: &str = "guest-tls";

/// Renames guest-following sources after whoever now fills their slot.
pub(crate) fn follow_guest_names(app: &AppHandle, room: &Room) {
    let state = app.state::<SetupState>();
    let mut service = lock(&state);
    let Some(named) = service
        .active()
        .and_then(|s| named_after_guests(&s.scenes, room))
    else {
        return;
    };
    if let Ok(setup) = service.configure(|setup| setup.scenes = named) {
        let _ = app.emit(AppEvent::SetupChanged.name(), &setup);
    }
}

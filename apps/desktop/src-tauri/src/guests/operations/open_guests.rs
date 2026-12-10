use super::super::cloudflared::find_cloudflared;
use super::super::hub::GuestHub;
use super::super::invite::Invite;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::{PAGE_DIR, TLS_DIR, follow_guest_names};
use crate::keychain::{Keychain, SecretName};
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};
use rollive_guest::{ChatLine, Room, TunnelMode};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug)]
pub struct OpenGuests;

impl Operation<AppHandle> for OpenGuests {
    const NAME: &'static str = "open_guests";
    const DESCRIPTION: &'static str =
        "Starts the guest server and tunnel if needed and returns the invitation link.";
    type Args = NoArgs;
    type Output = Invite;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Invite, OperationError> {
        tauri::async_runtime::block_on(perform(app.clone())).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle) -> Result<Invite, String> {
    let hub = app.state::<GuestHub>();
    let resources = app.path().resource_dir().map_err(|e| e.to_string())?;
    let tls_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join(TLS_DIR);
    let emitter = app.clone();
    let changed = Arc::new(move |room: &Room| {
        let _ = emitter.emit(AppEvent::GuestsRoom.name(), room);
        let (app, room) = (emitter.clone(), room.clone());
        // Off the guest server's thread, which may hold its own locks while it reports.
        tauri::async_runtime::spawn_blocking(move || follow_guest_names(&app, &room));
    });
    let chatter = app.clone();
    let chat = Arc::new(move |line: &ChatLine| {
        let _ = chatter.emit(AppEvent::GuestChat.name(), line);
    });
    let (settings, studio, domain) = {
        let state = app.state::<SetupState>();
        let service = lock(&state);
        let active = service.active();
        let settings = active.map_or_else(Default::default, |s| s.guests);
        let studio = active.map_or_else(String::new, |s| s.name.clone());
        (settings, studio, service.prefs().guest_domain.clone())
    };
    hub.set_settings(settings);
    hub.set_studio(&studio);
    let port = hub
        .open(&resources.join(PAGE_DIR), &tls_dir, changed, chat)
        .map_err(|e| e.to_string())?;
    let token = Keychain.secret(SecretName::CloudflareTunnel);
    let mode = if domain.is_empty() || token.is_empty() {
        TunnelMode::Quick
    } else {
        TunnelMode::Named {
            token,
            hostname: domain,
        }
    };
    let hub = hub.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let beside = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
        let mut bundled = vec![resources.as_path()];
        bundled.extend(beside.as_deref());
        let binary = find_cloudflared(&bundled, std::env::var_os("PATH").as_deref());
        hub.invite(port, binary.as_deref(), &mode)
    })
    .await
    .map_err(|e| e.to_string())
}

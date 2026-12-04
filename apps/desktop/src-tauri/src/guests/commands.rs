#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::sync::Arc;

use rollive_guest::{ChatLine, GuestSettings, Room, RoomError, TunnelMode};
use rollive_setup::Setup;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

use super::cloudflared::find_cloudflared;
use super::guest_names::named_after_guests;
use super::hub::GuestHub;
use super::invite::Invite;
use crate::keychain::{Keychain, SecretName};
use crate::setups::ServiceError;
use crate::setups::commands::SetupState;
use crate::shared::{AppEvent, lock};

const PAGE_DIR: &str = "guest-web";
const TLS_DIR: &str = "guest-tls";
/// Starts the guest server and tunnel if needed and returns the invitation link.
#[tauri::command]
pub async fn open_guests(app: AppHandle, hub: State<'_, GuestHub>) -> Result<Invite, String> {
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

#[tauri::command]
pub fn close_guests(hub: State<'_, GuestHub>) {
    hub.close();
}

#[tauri::command]
pub fn guest_room(hub: State<'_, GuestHub>) -> Room {
    hub.room()
}

/// Saves the active setup's guest settings and applies them to the open room.
#[tauri::command]
pub fn set_guest_settings(
    state: State<'_, SetupState>,
    hub: State<'_, GuestHub>,
    settings: GuestSettings,
) -> Result<Setup, ServiceError> {
    let setup = lock(&state).configure(|setup| setup.guests = settings)?;
    hub.set_settings(settings);
    Ok(setup)
}

#[tauri::command]
pub fn admit_guest(hub: State<'_, GuestHub>, id: Uuid) -> Result<(), RoomError> {
    tracing::info!(%id, "guest admitted");
    hub.admit(id)
}

#[tauri::command]
pub fn remove_guest(hub: State<'_, GuestHub>, id: Uuid) -> Result<(), RoomError> {
    hub.remove(id)
}

#[tauri::command]
pub fn send_guest_chat(hub: State<'_, GuestHub>, text: String) {
    hub.say(&text);
}

/// Stores the named-tunnel token in the system keychain; it never goes back to the webview.
#[tauri::command]
pub fn set_tunnel_token(token: String) -> Result<(), String> {
    Keychain
        .set_secret(SecretName::CloudflareTunnel, &token)
        .map_err(|e| e.to_string())
}

/// Renames guest-following sources after whoever now fills their slot.
fn follow_guest_names(app: &AppHandle, room: &Room) {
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

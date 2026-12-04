#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_guest::media::host_address;
use tauri::{AppHandle, State};

use super::connection::Connection;
use super::hub::RemoteHub;
use super::qr::connection_qr;
use super::service::configure;
use crate::keychain::{Keychain, SecretName};
use crate::setups::commands::SetupState;
use crate::shared::lock;

/// Stores the password in the keychain and restarts the server with it.
#[tauri::command]
pub fn set_remote_password(
    app: AppHandle,
    setups: State<'_, SetupState>,
    password: String,
) -> Result<(), String> {
    Keychain
        .set_secret(SecretName::RemotePassword, &password)
        .map_err(|e| e.to_string())?;
    let settings = lock(&setups).prefs().remote;
    configure(&app, settings);
    Ok(())
}

#[tauri::command]
pub fn remote_connection(hub: State<'_, RemoteHub>) -> Result<Option<Connection>, String> {
    let Some(port) = hub.port() else {
        return Ok(None);
    };
    let url = format!("ws://{}:{port}/", host_address());
    let qr = connection_qr(&url, &Keychain.secret(SecretName::RemotePassword))
        .map_err(|e| e.to_string())?;
    Ok(Some(Connection { url, qr }))
}

use rollive_guest::media::host_address;
use tauri::State;

use super::connection::Connection;
use super::hub::RemoteHub;
use super::qr::connection_qr;
use crate::keychain::{Keychain, SecretName};

/// Kept out of the catalog: the QR carries the remote password, which agents never read.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri passes managed state by value"
)]
pub fn remote_connection(hub: State<'_, RemoteHub>) -> Result<Option<Connection>, String> {
    let Some(port) = hub.port() else {
        return Ok(None);
    };
    let url = format!("ws://{}:{port}/", host_address());
    let qr = connection_qr(&url, &Keychain.secret(SecretName::RemotePassword))
        .map_err(|e| e.to_string())?;
    Ok(Some(Connection { url, qr }))
}

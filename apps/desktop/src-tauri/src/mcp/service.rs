use tauri::{AppHandle, Manager};
use uuid::Uuid;

use super::{AppTools, Discovery, McpHub};
use crate::keychain::{Keychain, SecretName};

fn new_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

fn token() -> String {
    let saved = Keychain.secret(SecretName::McpToken);
    if !saved.is_empty() {
        return saved;
    }
    let token = new_token();
    if let Err(error) = Keychain.set_secret(SecretName::McpToken, &token) {
        tracing::warn!(%error, "agent server token not saved");
    }
    token
}

/// Starts or stops the agent server and tells the stdio bridge where to find it.
pub fn configure(app: &AppHandle, enabled: bool) {
    let token = enabled.then(token);
    let tools = || AppTools { app: app.clone() };
    let server = match app.state::<McpHub>().apply(token.as_deref(), tools) {
        Ok(server) => server,
        Err(error) => {
            tracing::error!(%error, "agent server failed to start");
            None
        }
    };
    let discovery = Discovery {
        pid: std::process::id(),
        server,
    };
    if let Some(path) = Discovery::path()
        && let Err(error) = discovery.write(&path)
    {
        tracing::warn!(%error, "agent server discovery not written");
    }
}

/// A new token: connected agents are dropped and must use the new one.
pub fn regenerate_token(app: &AppHandle, enabled: bool) {
    if let Err(error) = Keychain.set_secret(SecretName::McpToken, &new_token()) {
        tracing::error!(%error, "agent server token not saved");
        return;
    }
    configure(app, enabled);
}

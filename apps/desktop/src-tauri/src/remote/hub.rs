use crate::shared::lock;
use std::sync::{Arc, Mutex};

use rollive_remote::{Handler, RemoteServer, RemoteState, StateSource};
use rollive_setup::RemoteSettings;

/// The running control server, restarted whenever its settings or password change.
#[derive(Debug, Clone, Default)]
pub struct RemoteHub {
    running: Arc<Mutex<Option<(RemoteSettings, String, RemoteServer)>>>,
}

impl RemoteHub {
    pub fn apply(
        &self,
        settings: RemoteSettings,
        password: &str,
        handler: Handler,
        state: StateSource,
    ) -> std::io::Result<()> {
        let mut running = lock(&self.running);
        let unchanged = running
            .as_ref()
            .is_some_and(|(s, p, _)| *s == settings && p == password);
        if unchanged {
            return Ok(());
        }
        *running = None;
        if settings.enabled && !password.is_empty() {
            let server = RemoteServer::start(settings.port, password, handler, state)?;
            *running = Some((settings, password.to_string(), server));
        }
        Ok(())
    }

    pub fn port(&self) -> Option<u16> {
        lock(&self.running)
            .as_ref()
            .map(|(_, _, server)| server.port())
    }

    pub fn publish(&self, state: RemoteState) {
        if let Some((_, _, server)) = lock(&self.running).as_ref() {
            server.publish(state);
        }
    }
}

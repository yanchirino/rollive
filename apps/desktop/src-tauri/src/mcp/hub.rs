use std::sync::{Arc, Mutex};

use rollive_mcp::{McpServer, Tools};

use super::McpEndpoint;
use crate::shared::lock;

/// The running agent server, restarted when the token changes.
#[derive(Debug, Default)]
pub struct McpHub {
    running: Mutex<Option<(String, McpServer)>>,
}

impl McpHub {
    /// Starts, keeps or stops the server; dropping it closes every agent session.
    pub fn apply<T: Tools>(
        &self,
        token: Option<&str>,
        tools: impl FnOnce() -> T,
    ) -> std::io::Result<Option<McpEndpoint>> {
        let mut running = lock(&self.running);
        if running.as_ref().map(|(current, _)| current.as_str()) != token {
            *running = None;
            if let Some(token) = token {
                let server = McpServer::start(Arc::new(tools()), token.to_owned())?;
                *running = Some((token.to_owned(), server));
            }
        }
        Ok(running.as_ref().map(|(token, server)| McpEndpoint {
            url: server.url(),
            token: token.clone(),
        }))
    }
}

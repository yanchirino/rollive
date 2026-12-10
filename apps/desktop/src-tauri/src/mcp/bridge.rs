use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::{Discovery, McpEndpoint};

pub const MCP_SUBCOMMAND: &str = "mcp";
const LAUNCH_WAIT: Duration = Duration::from_secs(30);
const POLL: Duration = Duration::from_millis(200);

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("no data folder for this user")]
    NoDataDir,
    #[error("Rollive could not be opened: {0}")]
    Launch(std::io::Error),
    #[error("Rollive did not open in time")]
    NotReady,
    #[error("agent access is off in Rollive; turn it on in Settings › MCP")]
    Disabled,
    #[error("{0}")]
    Relay(String),
}

/// `rollive mcp`: relays an MCP client on stdio to the app, opening the app when it is closed.
/// Returns the process exit code.
pub fn run_bridge() -> i32 {
    let outcome = endpoint().and_then(|endpoint| {
        tokio::runtime::Runtime::new()
            .map_err(|error| BridgeError::Relay(error.to_string()))?
            .block_on(rollive_mcp::bridge(&endpoint.url, &endpoint.token))
            .map_err(BridgeError::Relay)
    });
    match outcome {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

fn endpoint() -> Result<McpEndpoint, BridgeError> {
    let path = Discovery::path().ok_or(BridgeError::NoDataDir)?;
    let discovery = if let Some(discovery) = Discovery::read_live(&path) {
        discovery
    } else {
        launch()?;
        wait_for_app(&path)?
    };
    endpoint_of(discovery)
}

/// The server a running app announces, or why there is none.
pub fn endpoint_of(discovery: Discovery) -> Result<McpEndpoint, BridgeError> {
    discovery.server.ok_or(BridgeError::Disabled)
}

/// Opens the app detached from this process's stdio, which belongs to the MCP client.
fn launch() -> Result<(), BridgeError> {
    let exe = std::env::current_exe().map_err(BridgeError::Launch)?;
    Command::new(exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(BridgeError::Launch)
}

fn wait_for_app(path: &Path) -> Result<Discovery, BridgeError> {
    let start = Instant::now();
    while start.elapsed() < LAUNCH_WAIT {
        if let Some(discovery) = Discovery::read_live(path) {
            return Ok(discovery);
        }
        std::thread::sleep(POLL);
    }
    Err(BridgeError::NotReady)
}

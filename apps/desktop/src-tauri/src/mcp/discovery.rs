use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessesToUpdate, System};

use super::McpEndpoint;

/// The app's bundle identifier, which names its data folder; kept equal to `tauri.conf.json` and,
/// for debug builds, to `build.rs`.
pub const APP_ID: &str = if cfg!(debug_assertions) {
    "com.rollive.app.dev"
} else {
    "com.rollive.app"
};
const FILE: &str = "mcp.json";

/// What the running app tells the stdio bridge: its process, and the server when it is on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    pub pid: u32,
    pub server: Option<McpEndpoint>,
}

impl Discovery {
    pub fn path() -> Option<PathBuf> {
        dirs::data_dir().map(|dir| dir.join(APP_ID).join(FILE))
    }

    pub fn read(path: &Path) -> Option<Self> {
        serde_json::from_slice(&fs::read(path).ok()?).ok()
    }

    /// The file's contents, if the process that wrote it is still alive.
    pub fn read_live(path: &Path) -> Option<Self> {
        let discovery = Self::read(path)?;
        let pid = Pid::from_u32(discovery.pid);
        let mut system = System::new().ok()?;
        system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
        system.process(pid).is_some().then_some(discovery)
    }

    /// Readable by the user alone, since it carries the token.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        io::Write::write_all(&mut options.open(path)?, &serde_json::to_vec(self)?)
    }
}

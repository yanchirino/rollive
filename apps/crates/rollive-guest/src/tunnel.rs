use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const QUICK_DOMAIN: &str = ".trycloudflare.com";
const SCHEME: &str = "https://";
const READY_TIMEOUT: Duration = Duration::from_secs(30);

/// The public address in a `cloudflared` log line, if the line announces one.
pub fn quick_url(line: &str) -> Option<String> {
    let start = line.find(SCHEME)?;
    let url: String = line[start..]
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '|')
        .collect();
    url.ends_with(QUICK_DOMAIN).then_some(url)
}

/// How the tunnel is reached: a throwaway quick tunnel, or a named one on the user's domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TunnelMode {
    Quick,
    Named { token: String, hostname: String },
}

/// A running `cloudflared` exposing the local guest server; stopped on drop.
#[derive(Debug)]
pub struct Tunnel {
    child: Child,
    url: String,
}

impl Tunnel {
    pub fn start(binary: &Path, local: &str, mode: &TunnelMode) -> std::io::Result<Self> {
        let mut command = Command::new(binary);
        command.args(["tunnel", "--no-autoupdate"]);
        match mode {
            TunnelMode::Quick => command.args(["--url", local]),
            TunnelMode::Named { token, .. } => {
                command.args(["run", "--url", local, "--token", token])
            }
        };
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let url = match mode {
            TunnelMode::Named { hostname, .. } => format!("{SCHEME}{hostname}"),
            TunnelMode::Quick => {
                let stderr = child.stderr.take().ok_or(std::io::ErrorKind::BrokenPipe)?;
                if let Some(url) = announced(stderr) {
                    url
                } else {
                    let _ = child.kill();
                    return Err(std::io::ErrorKind::TimedOut.into());
                }
            }
        };
        Ok(Self { child, url })
    }

    pub fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Waits for the quick-tunnel address, then keeps draining the log so the pipe never fills.
fn announced(stderr: impl std::io::Read + Send + 'static) -> Option<String> {
    let (found, url) = mpsc::channel();
    thread::spawn(move || {
        let mut sent = false;
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if !sent && let Some(address) = quick_url(&line) {
                sent = found.send(address).is_ok();
            }
        }
    });
    url.recv_timeout(READY_TIMEOUT).ok()
}

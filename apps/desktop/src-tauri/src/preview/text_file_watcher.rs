use crate::shared::lock;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use rollive_content::read_text_file;

/// How often a text file's modification time is checked.
pub const TEXT_FILE_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
struct Latest {
    version: u64,
    text: Option<String>,
}

/// Reads a text file on its own thread whenever its modification time changes, so the render
/// thread never waits on the disk. Dropping it stops the thread.
#[derive(Debug)]
pub struct TextFileWatcher {
    latest: Arc<Mutex<Latest>>,
    stop: Arc<AtomicBool>,
}

impl TextFileWatcher {
    /// Watches `path`, keeping only its last `last_lines` lines when given.
    pub fn spawn(path: PathBuf, last_lines: Option<u32>, interval: Duration) -> Self {
        let latest = Arc::new(Mutex::new(Latest::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (shared, stopped) = (latest.clone(), stop.clone());
        thread::spawn(move || {
            let mut seen: Option<Option<SystemTime>> = None;
            while !stopped.load(Ordering::Relaxed) {
                let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                if seen != Some(modified) {
                    seen = Some(modified);
                    let text = read_text_file(&path, last_lines).ok();
                    let mut latest = lock(&shared);
                    latest.version += 1;
                    latest.text = text;
                }
                thread::sleep(interval);
            }
        });
        Self { latest, stop }
    }

    /// How many times the file was read, and what it held the last time; `None` when it could
    /// not be read.
    pub fn latest(&self) -> (u64, Option<String>) {
        let latest = lock(&self.latest);
        (latest.version, latest.text.clone())
    }
}

impl Drop for TextFileWatcher {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

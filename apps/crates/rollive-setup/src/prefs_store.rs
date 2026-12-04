use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::app_prefs::AppPrefs;
use crate::error::Result;
use crate::write_atomic::write_atomic;

const PREFS_FILE: &str = "prefs.json";

/// The app preferences, kept as `prefs.json` in `dir`.
#[derive(Debug, Clone)]
pub struct PrefsStore {
    path: PathBuf,
}

impl PrefsStore {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join(PREFS_FILE),
        }
    }

    /// The saved preferences, or the defaults when none were saved yet.
    pub fn load(&self) -> Result<AppPrefs> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(AppPrefs::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, prefs: &AppPrefs) -> Result<()> {
        write_atomic(&self.path, &serde_json::to_vec_pretty(prefs)?)
    }
}

use crate::shared::lock;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rollive_ext::{ExtError, ExtEvent, Extensions};
use rollive_remote::Handler;

/// Scripts loaded from the plugins folder; reloaded on demand.
#[derive(Debug, Clone)]
pub struct ExtHub {
    dir: PathBuf,
    extensions: Arc<Mutex<Extensions>>,
}

impl ExtHub {
    pub fn new(dir: &Path) -> Result<Self, ExtError> {
        std::fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_path_buf(),
            extensions: Arc::new(Mutex::new(Extensions::new()?)),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn reload(&self, requester: &Handler) -> Result<Vec<String>, ExtError> {
        let mut extensions = lock(&self.extensions);
        extensions.load_dir(&self.dir, requester)?;
        Ok(extensions.names())
    }

    pub fn names(&self) -> Vec<String> {
        lock(&self.extensions).names()
    }

    pub fn dispatch(&self, events: &[ExtEvent]) {
        let mut extensions = lock(&self.extensions);
        for event in events {
            extensions.dispatch(event);
        }
    }
}

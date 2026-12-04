use std::path::Path;

use rollive_remote::Handler;
use wasmtime::Engine;

use super::ext_event::ExtEvent;
use super::extension::Extension;
use crate::error::ExtError;
use crate::runtime::sandbox_engine;

const WASM: &str = "wasm";

/// Every script found in the plugins folder.
#[derive(Debug)]
pub struct Extensions {
    engine: Engine,
    loaded: Vec<Extension>,
}

impl Extensions {
    pub fn new() -> Result<Self, ExtError> {
        Ok(Self {
            engine: sandbox_engine()?,
            loaded: Vec::new(),
        })
    }

    /// Loads every `.wasm` in `dir`; a broken file is logged and skipped.
    pub fn load_dir(&mut self, dir: &Path, requester: &Handler) -> Result<(), ExtError> {
        self.loaded.clear();
        if !dir.exists() {
            return Ok(());
        }
        let mut paths: Vec<_> = std::fs::read_dir(dir)?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().is_some_and(|e| e == WASM))
            .collect();
        paths.sort();
        for path in paths {
            let name = path
                .file_stem()
                .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            let loaded = std::fs::read(&path)
                .map_err(ExtError::from)
                .and_then(|wasm| Extension::load(&self.engine, &name, &wasm, requester.clone()));
            match loaded {
                Ok(extension) => self.loaded.push(extension),
                Err(error) => tracing::warn!(%name, %error, "extension skipped"),
            }
        }
        Ok(())
    }

    pub fn names(&self) -> Vec<String> {
        self.loaded.iter().map(|e| e.name().to_string()).collect()
    }

    pub fn dispatch(&mut self, event: &ExtEvent) {
        for extension in &mut self.loaded {
            if let Err(error) = extension.dispatch(event) {
                tracing::warn!(name = %extension.name(), %error, "extension failed on event");
            }
        }
    }
}

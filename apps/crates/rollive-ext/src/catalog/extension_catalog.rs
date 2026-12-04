use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use wasmtime::Engine;

use super::installed::Installed;
use crate::error::ExtError;
use crate::runtime::{LoadedExtension, sandbox_engine};
use crate::spec::Manifest;

/// Binary modules, and the text format for extensions written by hand.
pub const EXTENSION_FILE_TYPES: [&str; 2] = ["wasm", "wat"];

/// The extensions the user installed, one file per manifest id in the extensions folder.
#[derive(Debug)]
pub struct ExtensionCatalog {
    engine: Engine,
    dir: PathBuf,
    installed: BTreeMap<String, Installed>,
}

fn is_extension_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSION_FILE_TYPES.contains(&e))
}

impl ExtensionCatalog {
    pub fn open(dir: &Path) -> Result<Self, ExtError> {
        std::fs::create_dir_all(dir)?;
        let mut catalog = Self {
            engine: sandbox_engine()?,
            dir: dir.to_path_buf(),
            installed: BTreeMap::new(),
        };
        catalog.rescan()?;
        Ok(catalog)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Reads the folder again; a broken file or a repeated id is logged and skipped.
    pub fn rescan(&mut self) -> Result<(), ExtError> {
        self.installed.clear();
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&self.dir)?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| is_extension_file(path))
            .collect();
        paths.sort();
        for path in paths {
            match self.compile(&path) {
                Ok(loaded) if !self.installed.contains_key(&loaded.manifest().id) => {
                    self.installed
                        .insert(loaded.manifest().id.clone(), Installed { path, loaded });
                }
                Ok(loaded) => {
                    tracing::warn!(id = %loaded.manifest().id, "repeated extension skipped");
                }
                Err(error) => {
                    tracing::warn!(path = %path.display(), %error, "extension skipped");
                }
            }
        }
        Ok(())
    }

    fn compile(&self, path: &Path) -> Result<LoadedExtension, ExtError> {
        LoadedExtension::compile(&self.engine, &std::fs::read(path)?)
    }

    /// Checks `file` and copies it into the folder, replacing any version with the same id.
    pub fn install(&mut self, file: &Path) -> Result<Manifest, ExtError> {
        let Some(kind) = file
            .extension()
            .and_then(|e| e.to_str())
            .filter(|_| is_extension_file(file))
        else {
            return Err(ExtError::UnsupportedFile);
        };
        let loaded = self.compile(file)?;
        let manifest = loaded.manifest().clone();
        let target = self.dir.join(format!("{}.{kind}", manifest.id));
        if let Some(old) = self.installed.remove(&manifest.id)
            && old.path != target
        {
            std::fs::remove_file(&old.path)?;
        }
        if file != target {
            std::fs::copy(file, &target)?;
        }
        self.installed.insert(
            manifest.id.clone(),
            Installed {
                path: target,
                loaded,
            },
        );
        Ok(manifest)
    }

    pub fn remove(&mut self, id: &str) -> Result<(), ExtError> {
        let installed = self
            .installed
            .remove(id)
            .ok_or_else(|| ExtError::NotInstalled(id.to_string()))?;
        std::fs::remove_file(installed.path)?;
        Ok(())
    }

    /// Every installed manifest, by name.
    pub fn manifests(&self) -> Vec<Manifest> {
        let mut manifests: Vec<Manifest> = self
            .installed
            .values()
            .map(|i| i.loaded.manifest().clone())
            .collect();
        manifests.sort_by_key(|m| m.name.to_lowercase());
        manifests
    }

    pub fn get(&self, id: &str) -> Option<LoadedExtension> {
        self.installed.get(id).map(|i| i.loaded.clone())
    }
}

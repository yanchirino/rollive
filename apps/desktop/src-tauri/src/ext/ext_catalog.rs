use crate::shared::lock;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use rollive_ext::{ExtError, ExtensionCatalog, LoadedExtension, Manifest};

/// The installed source and filter extensions, shared by the commands and the render thread.
#[derive(Debug, Clone)]
pub struct ExtCatalog {
    catalog: Arc<Mutex<ExtensionCatalog>>,
}

impl ExtCatalog {
    pub fn open(dir: &Path) -> Result<Self, ExtError> {
        Ok(Self {
            catalog: Arc::new(Mutex::new(ExtensionCatalog::open(dir)?)),
        })
    }

    pub fn manifests(&self) -> Vec<Manifest> {
        lock(&self.catalog).manifests()
    }

    pub fn install(&self, file: &Path) -> Result<Manifest, ExtError> {
        lock(&self.catalog).install(file)
    }

    pub fn remove(&self, id: &str) -> Result<(), ExtError> {
        lock(&self.catalog).remove(id)
    }

    /// The installed extensions not in `disabled`, by id.
    pub fn enabled(&self, disabled: &[String]) -> HashMap<String, LoadedExtension> {
        let catalog = lock(&self.catalog);
        catalog
            .manifests()
            .into_iter()
            .filter(|m| !disabled.contains(&m.id))
            .filter_map(|m| Some((m.id.clone(), catalog.get(&m.id)?)))
            .collect()
    }
}

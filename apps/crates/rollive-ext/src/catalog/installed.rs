use std::path::PathBuf;

use crate::runtime::LoadedExtension;

/// An extension file in the extensions folder and its compiled module.
#[derive(Debug, Clone)]
pub struct Installed {
    pub path: PathBuf,
    pub loaded: LoadedExtension,
}

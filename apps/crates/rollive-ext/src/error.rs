use crate::spec::ManifestError;

#[derive(Debug, thiserror::Error)]
pub enum ExtError {
    #[error("wasm: {0}")]
    Wasm(#[from] wasmtime::Error),
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
    #[error("manifest: {0}")]
    Manifest(#[from] ManifestError),
    #[error("missing export `{0}`")]
    MissingExport(&'static str),
    #[error("buffer outside the extension's memory")]
    OutOfBounds,
    #[error("extension used as the wrong kind")]
    WrongKind,
    #[error("not an extension file")]
    UnsupportedFile,
    #[error("extension {0:?} is not installed")]
    NotInstalled(String),
}

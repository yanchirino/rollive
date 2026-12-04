use std::io;

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("invalid setup file: {0}")]
    Json(#[from] serde_json::Error),
    #[error("setup file has no version")]
    MissingVersion,
    #[error("setup was made by a newer Rollive (version {0})")]
    NewerVersion(u64),
    #[error("setup not found: {0}")]
    NotFound(String),
    #[error("a setup named {0} already exists")]
    Exists(String),
    #[error("invalid setup name")]
    InvalidName,
    #[error("transition not found")]
    TransitionNotFound,
    #[error("cut and fade always exist and keep their kind")]
    BuiltInTransition,
    #[error("transition duration out of range: {0} ms")]
    DurationOutOfRange(u32),
}

pub type Result<T> = std::result::Result<T, SetupError>;

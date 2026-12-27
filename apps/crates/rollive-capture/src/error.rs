#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("capture backend: {0}")]
    Backend(String),
    #[error("capture target not found: {0}")]
    NotFound(String),
    #[error("the system does not let Rollive record the screen")]
    ScreenDenied,
}

impl CaptureError {
    pub(crate) fn backend(error: impl std::fmt::Display) -> Self {
        Self::Backend(error.to_string())
    }
}

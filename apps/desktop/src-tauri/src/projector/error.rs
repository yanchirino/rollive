use crate::shared::serialize_as_message;

#[derive(Debug, thiserror::Error)]
pub enum ProjectorError {
    #[error(transparent)]
    Window(#[from] tauri::Error),
    #[error(transparent)]
    Setup(#[from] crate::setups::ServiceError),
}

serialize_as_message!(ProjectorError);

pub type Result<T> = std::result::Result<T, ProjectorError>;

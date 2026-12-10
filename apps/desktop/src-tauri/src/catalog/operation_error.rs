use crate::shared::serialize_as_message;

#[derive(Debug, thiserror::Error)]
pub enum OperationError {
    #[error("unknown operation {0}")]
    Unknown(String),
    #[error("invalid arguments: {0}")]
    InvalidArgs(serde_json::Error),
    #[error("unserializable result: {0}")]
    Output(serde_json::Error),
    #[error(transparent)]
    Setup(#[from] crate::setups::ServiceError),
    #[error("{0}")]
    Failed(String),
}

impl OperationError {
    pub fn failed(error: impl std::fmt::Display) -> Self {
        Self::Failed(error.to_string())
    }
}

serialize_as_message!(OperationError);

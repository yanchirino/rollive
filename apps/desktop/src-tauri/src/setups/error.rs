use crate::shared::serialize_as_message;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error(transparent)]
    Setup(#[from] rollive_setup::SetupError),
    #[error(transparent)]
    Scene(#[from] rollive_scene::SceneError),
    #[error("no active setup")]
    NoActiveSetup,
    #[error("the vertical canvas cannot change while it is recorded or live")]
    VerticalOnAir,
    #[error("the setup has no vertical canvas")]
    NoVertical,
    #[error("a destination is streaming the vertical canvas and the setup has none")]
    VerticalStreaming,
    #[error("the broadcast format cannot change while live")]
    FormatWhileLive,
    #[error("a scene transition is running")]
    TransitionRunning,
}

serialize_as_message!(ServiceError);

pub type Result<T> = std::result::Result<T, ServiceError>;

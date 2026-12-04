#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("ffmpeg: {0}")]
    Ffmpeg(#[from] ffmpeg_next::Error),
    #[error("no H.264 encoder available")]
    NoEncoder,
    #[error("no decodable video in the file")]
    NoVideo,
    #[error("the replay buffer is still empty")]
    NothingToSave,
    #[error("container could not be written")]
    Container,
    #[error("encoder stopped: {0}")]
    Encoder(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

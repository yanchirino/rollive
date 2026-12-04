#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
    #[error("text has no visible pixels")]
    EmptyText,
    #[error("pixel buffer does not match its size")]
    BadFrame,
    #[error("video: {0}")]
    Video(#[from] ffmpeg_next::Error),
    #[error("file has no video stream")]
    NoVideo,
    #[error("file has no audio stream")]
    NoAudio,
    #[error("input has neither video nor audio")]
    NoMedia,
    #[error("input cannot seek")]
    NotSeekable,
    #[error("unknown input format")]
    UnknownFormat,
    #[error("not a valid colour table")]
    BadLut,
    #[error("file: {0}")]
    Io(#[from] std::io::Error),
}

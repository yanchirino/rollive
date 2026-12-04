#[derive(Debug, thiserror::Error)]
pub enum BroadcastError {
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("the token expired or was revoked")]
    Unauthorized,
    #[error("the platform returned no {0}")]
    Missing(&'static str),
    #[error("this platform has no account API")]
    Unsupported,
}

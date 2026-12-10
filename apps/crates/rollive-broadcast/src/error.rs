#[derive(Debug, thiserror::Error)]
pub enum BroadcastError {
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("the platform refused the request ({status}): {reason}")]
    Refused { status: u16, reason: String },
    #[error("the token expired or was revoked")]
    Unauthorized,
    #[error("the platform returned no {0}")]
    Missing(&'static str),
    #[error("this platform has no account API")]
    Unsupported,
}

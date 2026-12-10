use rollive_broadcast::BroadcastError;

#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    #[error("websocket: {0}")]
    Socket(#[from] tungstenite::Error),
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Api(#[from] BroadcastError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no live chat is running on this account")]
    NoLiveChat,
    #[error("authorization was denied or malformed")]
    Denied,
    #[error("the chat server refused the connection: {0}")]
    Rejected(String),
}

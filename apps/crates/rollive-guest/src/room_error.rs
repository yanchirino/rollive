use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, export_to = "../../../../guest-web/src/bindings/")
)]
#[serde(rename_all = "camelCase")]
pub enum RoomError {
    #[error("the studio is full")]
    Full,
    #[error("a name is required")]
    NameRequired,
    #[error("audio-only guests are not allowed")]
    AudioOnlyNotAllowed,
    #[error("no such guest")]
    UnknownGuest,
}

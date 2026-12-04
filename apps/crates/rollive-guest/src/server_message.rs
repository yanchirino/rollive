use serde::{Deserialize, Serialize};

use crate::on_air::OnAir;
use crate::room_error::RoomError;

/// What the studio sends back to the guest page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, export_to = "../../../../guest-web/src/bindings/")
)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMessage {
    Waiting,
    Admitted,
    Removed,
    Answer {
        sdp: String,
    },
    Refused {
        reason: RoomError,
    },
    /// `author` is `None` for the studio.
    Chat {
        author: Option<String>,
        text: String,
    },
    OnAir(OnAir),
}

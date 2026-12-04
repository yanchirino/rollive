use serde::{Deserialize, Serialize};

/// What the guest page sends over the signaling socket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, export_to = "../../../../guest-web/src/bindings/")
)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GuestMessage {
    Join {
        name: String,
        agent: String,
        #[serde(default)]
        audio_only: bool,
        /// Kept by the guest's browser, so a reload or a cut gets the same slot back.
        #[serde(default)]
        token: Option<String>,
    },
    /// A complete SDP offer with ICE candidates already gathered (no trickle).
    Offer {
        sdp: String,
    },
    Chat {
        text: String,
    },
}

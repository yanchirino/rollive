use serde::{Deserialize, Serialize};

/// Whether the studio is broadcasting or recording, as admitted guests are told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, export_to = "../../../../guest-web/src/bindings/")
)]
pub struct OnAir {
    pub live: bool,
    pub recording: bool,
}

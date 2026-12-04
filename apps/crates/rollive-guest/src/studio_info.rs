use serde::{Deserialize, Serialize};

/// What the join page shows before the guest opens the signaling socket.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(export, export_to = "../../../../guest-web/src/bindings/")
)]
pub struct StudioInfo {
    pub name: String,
}

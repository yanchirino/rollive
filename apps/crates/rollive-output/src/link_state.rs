use serde::{Deserialize, Serialize};

/// Connection state of one streaming destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum LinkState {
    #[default]
    Connecting,
    Live,
    Reconnecting,
    /// The destination can never work (malformed address or passphrase, missing protocol).
    Failed,
}

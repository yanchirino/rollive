use serde::Serialize;

/// The link guests open; `tunneled` is false when only the local network can reach it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Invite {
    pub url: String,
    pub tunneled: bool,
}

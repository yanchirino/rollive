use serde::Serialize;

/// What the Settings window shows to pair a remote panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub url: String,
    /// An SVG data URL encoding the URL and password.
    pub qr: String,
}

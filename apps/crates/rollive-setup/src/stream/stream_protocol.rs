use serde::{Deserialize, Serialize};

const RTMP: &str = "rtmp://";
const RTMPS: &str = "rtmps://";
const SRT: &str = "srt://";
const HTTP: &str = "http://";
const HTTPS: &str = "https://";

/// Transport a destination streams over.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum StreamProtocol {
    #[default]
    Rtmp,
    Srt,
    Whip,
}

impl StreamProtocol {
    pub fn from_url(url: &str) -> Option<Self> {
        let lower = url.trim().to_ascii_lowercase();
        if lower.starts_with(RTMP) || lower.starts_with(RTMPS) {
            Some(Self::Rtmp)
        } else if lower.starts_with(SRT) {
            Some(Self::Srt)
        } else if lower.starts_with(HTTP) || lower.starts_with(HTTPS) {
            Some(Self::Whip)
        } else {
            None
        }
    }

    /// Whether `url` is a server address for this transport.
    pub fn accepts(self, url: &str) -> bool {
        Self::from_url(url) == Some(self)
    }
}

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::Platform;
use crate::stream::{SrtSettings, StreamProtocol};

const SEPARATOR: char = '/';

/// A streaming target shared by every setup. Its secret (RTMP stream key, SRT passphrase or WHIP bearer token) lives
/// in the OS keychain under `id`, never in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Destination {
    pub id: Uuid,
    pub platform: Platform,
    pub name: String,
    /// Only used by custom destinations.
    #[serde(default)]
    pub server: String,
    /// Channel whose chat the panel follows (Twitch login, Kick slug).
    #[serde(default)]
    pub channel: String,
    /// Only custom destinations choose it; platforms ingest over RTMP.
    #[serde(default)]
    pub protocol: StreamProtocol,
    #[serde(default)]
    pub srt: SrtSettings,
}

impl Destination {
    pub fn new(platform: Platform, name: &str, server: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            platform,
            name: name.into(),
            server: server.into(),
            channel: String::new(),
            protocol: StreamProtocol::from_url(server).unwrap_or_default(),
            srt: SrtSettings::default(),
        }
    }

    pub fn protocol(&self) -> StreamProtocol {
        match self.platform {
            Platform::Custom => self.protocol,
            _ => StreamProtocol::Rtmp,
        }
    }

    /// The server address the link connects to; over RTMP the key is its last path segment.
    pub fn url(&self, key: &str) -> String {
        let server = self.platform.ingest().unwrap_or(&self.server).trim();
        if key.is_empty() || self.protocol() != StreamProtocol::Rtmp {
            return server.to_string();
        }
        format!("{}{SEPARATOR}{key}", server.trim_end_matches(SEPARATOR))
    }
}

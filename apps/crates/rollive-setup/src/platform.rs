use serde::{Deserialize, Serialize};

/// Where a destination streams to; known platforms bring their ingest server.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Platform {
    Twitch,
    Youtube,
    Kick,
    #[default]
    Custom,
}

impl Platform {
    /// Platforms with accounts to sign in to; custom destinations only take a stream key.
    pub fn with_accounts() -> [Self; 3] {
        [Self::Twitch, Self::Youtube, Self::Kick]
    }

    /// The name the platform is stored under, as serde writes it.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Twitch => "twitch",
            Self::Youtube => "youtube",
            Self::Kick => "kick",
            Self::Custom => "custom",
        }
    }

    /// `None` for custom destinations, whose server the user types.
    pub fn ingest(self) -> Option<&'static str> {
        match self {
            Self::Twitch => Some("rtmp://live.twitch.tv/app"),
            Self::Youtube => Some("rtmp://a.rtmp.youtube.com/live2"),
            Self::Kick => Some("rtmps://fa723fc1b171.global-contribute.live-video.net/app"),
            Self::Custom => None,
        }
    }

    /// Highest video bitrate the platform accepts.
    pub fn max_kbps(self) -> u32 {
        match self {
            Self::Twitch | Self::Custom => 6000,
            Self::Kick => 8000,
            Self::Youtube => 9000,
        }
    }
}

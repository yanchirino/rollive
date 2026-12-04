use rollive_setup::StreamProtocol;

use super::srt_endpoint::SrtEndpoint;
use super::whip_endpoint::WhipEndpoint;

/// Where one link streams to, with the secret its transport needs.
#[derive(Clone, PartialEq, Eq)]
pub enum LinkEndpoint {
    /// The URL already carries the stream key as its last segment.
    Rtmp(String),
    Srt(SrtEndpoint),
    Whip(WhipEndpoint),
}

impl LinkEndpoint {
    pub fn protocol(&self) -> StreamProtocol {
        match self {
            Self::Rtmp(_) => StreamProtocol::Rtmp,
            Self::Srt(_) => StreamProtocol::Srt,
            Self::Whip(_) => StreamProtocol::Whip,
        }
    }

    /// The server address, secrets included when the transport puts them there (RTMP).
    pub fn url(&self) -> &str {
        match self {
            Self::Rtmp(url) => url,
            Self::Srt(srt) => &srt.url,
            Self::Whip(whip) => &whip.url,
        }
    }
}

/// Only the transport: every variant holds a secret.
impl std::fmt::Debug for LinkEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("LinkEndpoint")
            .field(&self.protocol())
            .finish()
    }
}

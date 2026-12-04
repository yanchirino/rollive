use crate::endpoint::LinkEndpoint;

/// One destination to stream to; `vod` adds the VOD audio track (Twitch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkTarget {
    pub endpoint: LinkEndpoint,
    pub vod: bool,
}

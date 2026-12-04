use rollive_output::LinkEndpoint;
use uuid::Uuid;

/// A destination ready to connect: its id for reporting, where to stream with its secret and
/// whether it takes the VOD track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub id: Uuid,
    pub endpoint: LinkEndpoint,
    pub vod: bool,
}

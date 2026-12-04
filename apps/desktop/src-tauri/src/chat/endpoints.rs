use rollive_broadcast::{kick, twitch, youtube};
use rollive_chat::kick::{KICK_PUSHER, KICK_SITE};
use rollive_chat::twitch::TWITCH_IRC;

/// Where each chat service lives; tests point these at local fakes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    pub twitch_irc: String,
    pub helix: String,
    pub youtube: String,
    pub kick_pusher: String,
    pub kick_site: String,
    pub kick_api: String,
}

impl Endpoints {
    pub fn live() -> Self {
        Self {
            twitch_irc: TWITCH_IRC.into(),
            helix: twitch::API.into(),
            youtube: youtube::API.into(),
            kick_pusher: KICK_PUSHER.into(),
            kick_site: KICK_SITE.into(),
            kick_api: kick::API.into(),
        }
    }
}

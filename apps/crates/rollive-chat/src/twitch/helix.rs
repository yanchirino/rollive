use reqwest::Method;
use rollive_broadcast::{Data, Session, send, twitch};
use serde_json::json;

use super::badge_images::{BadgeImages, BadgeSet};
use crate::error::ChatError;

/// Twitch moderation, which IRC no longer offers.
#[derive(Debug)]
pub struct Helix {
    session: Session,
    broadcaster: String,
    moderator: String,
}

impl Helix {
    /// The token's own user moderates the `channel` broadcaster.
    pub fn connect(
        api: &str,
        client_id: &str,
        token: &str,
        channel: &str,
    ) -> Result<Self, ChatError> {
        let session = Session::new(api, client_id, token);
        let moderator = twitch::user_id(&session, None)?;
        let broadcaster = twitch::user_id(&session, Some(channel))?;
        Ok(Self {
            session,
            broadcaster,
            moderator,
        })
    }

    pub fn delete(&self, message_id: &str) -> Result<(), ChatError> {
        send(
            self.session
                .request(Method::DELETE, "/moderation/chat")
                .query(&[
                    ("broadcaster_id", self.broadcaster.as_str()),
                    ("moderator_id", self.moderator.as_str()),
                    ("message_id", message_id),
                ]),
        )?;
        Ok(())
    }

    pub fn timeout(&self, user_id: &str, seconds: u32) -> Result<(), ChatError> {
        send(
            self.session
                .request(Method::POST, "/moderation/bans")
                .query(&[
                    ("broadcaster_id", self.broadcaster.as_str()),
                    ("moderator_id", self.moderator.as_str()),
                ])
                .json(&json!({ "data": { "user_id": user_id, "duration": seconds } })),
        )?;
        Ok(())
    }

    /// Global badges first so the channel's own subscriber badges replace them.
    pub fn badge_images(&self) -> Result<BadgeImages, ChatError> {
        let global = self
            .session
            .get::<Data<BadgeSet>>("/chat/badges/global", &[])?;
        let channel = self
            .session
            .get::<Data<BadgeSet>>("/chat/badges", &[("broadcaster_id", &self.broadcaster)])?;
        Ok(BadgeImages::from_sets(
            global.data.into_iter().chain(channel.data),
        ))
    }
}

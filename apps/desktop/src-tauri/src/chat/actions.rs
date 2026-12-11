use std::collections::HashMap;

use rollive_auth::Provider;
use rollive_broadcast::BroadcastError;
use rollive_chat::ChatError;
use rollive_chat::kick::KickApi;
use rollive_chat::twitch::{Helix, TwitchChat};
use rollive_chat::youtube::YoutubeChat;
use rollive_setup::Platform;

use super::endpoints::Endpoints;
use super::readers::ChatTarget;

/// Kick expresses bans in minutes, the others in seconds.
const TIMEOUT_SECONDS: u32 = 600;
const SECONDS_PER_MINUTE: u32 = 60;

/// Authenticated connections for posting and moderating, opened on first use and reopened
/// after any failure.
#[derive(Debug, Default)]
pub struct ChatActions {
    twitch: Option<TwitchChat>,
    helix: Option<Helix>,
    youtube: Option<YoutubeChat>,
    kick: Option<KickApi>,
    /// YouTube lifts a ban by its id, so each one made here is kept by author.
    bans: HashMap<String, String>,
}

impl ChatActions {
    pub fn send(
        &mut self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token: &str,
        text: &str,
    ) -> Result<(), ChatError> {
        match target.platform {
            Platform::Twitch => {
                if let Some(chat) = self.twitch.as_mut()
                    && chat.send(text).is_ok()
                {
                    return Ok(());
                }
                let account = Some((target.channel.as_str(), token));
                let mut chat =
                    TwitchChat::connect(&endpoints.twitch_irc, &target.channel, account)?;
                chat.send(text)?;
                self.twitch = Some(chat);
                Ok(())
            }
            Platform::Youtube => retry(
                &mut self.youtube,
                || youtube(endpoints, token),
                |c| c.send(text),
            ),
            Platform::Kick => retry(
                &mut self.kick,
                || kick(endpoints, target, token),
                |c| c.send(text),
            ),
            Platform::Custom => Ok(()),
        }
    }

    pub fn delete(
        &mut self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token: &str,
        message_id: &str,
    ) -> Result<(), ChatError> {
        match target.platform {
            Platform::Twitch => retry(
                &mut self.helix,
                || helix(endpoints, target, token),
                |h| h.delete(message_id),
            ),
            Platform::Youtube => retry(
                &mut self.youtube,
                || youtube(endpoints, token),
                |c| c.delete(message_id),
            ),
            Platform::Kick => retry(
                &mut self.kick,
                || kick(endpoints, target, token),
                |c| c.delete(message_id),
            ),
            Platform::Custom => Ok(()),
        }
    }

    pub fn timeout(
        &mut self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token: &str,
        author_id: &str,
    ) -> Result<(), ChatError> {
        match target.platform {
            Platform::Twitch => retry(
                &mut self.helix,
                || helix(endpoints, target, token),
                |h| h.timeout(author_id, TIMEOUT_SECONDS),
            ),
            Platform::Youtube => retry(
                &mut self.youtube,
                || youtube(endpoints, token),
                |c| c.timeout(author_id, TIMEOUT_SECONDS),
            ),
            Platform::Kick => retry(
                &mut self.kick,
                || kick(endpoints, target, token),
                |c| c.timeout(author_id, TIMEOUT_SECONDS / SECONDS_PER_MINUTE),
            ),
            Platform::Custom => Ok(()),
        }
    }

    /// Permanent bans exist only on YouTube.
    pub fn ban(
        &mut self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token: &str,
        author_id: &str,
    ) -> Result<(), ChatError> {
        if target.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported.into());
        }
        let ban = retry(
            &mut self.youtube,
            || youtube(endpoints, token),
            |c| c.ban(author_id),
        )?;
        self.bans.insert(author_id.to_owned(), ban);
        Ok(())
    }

    pub fn unban(
        &mut self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token: &str,
        author_id: &str,
    ) -> Result<(), ChatError> {
        if target.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported.into());
        }
        let ban = self
            .bans
            .get(author_id)
            .ok_or(BroadcastError::Missing("ban"))?
            .clone();
        retry(
            &mut self.youtube,
            || youtube(endpoints, token),
            |c| c.unban(&ban),
        )?;
        self.bans.remove(author_id);
        Ok(())
    }
}

pub fn helix(endpoints: &Endpoints, target: &ChatTarget, token: &str) -> Result<Helix, ChatError> {
    let client_id = Provider::of(Platform::Twitch)
        .and_then(|p| p.client_id)
        .ok_or(ChatError::Denied)?;
    Helix::connect(&endpoints.helix, client_id, token, &target.channel)
}

fn youtube(endpoints: &Endpoints, token: &str) -> Result<YoutubeChat, ChatError> {
    YoutubeChat::connect(&endpoints.youtube, token)
}

fn kick(endpoints: &Endpoints, target: &ChatTarget, token: &str) -> Result<KickApi, ChatError> {
    KickApi::connect(&endpoints.kick_api, token, &target.channel)
}

/// Uses the cached client, or opens one, and drops it if the action fails.
fn retry<C, T>(
    slot: &mut Option<C>,
    open: impl FnOnce() -> Result<C, ChatError>,
    act: impl FnOnce(&C) -> Result<T, ChatError>,
) -> Result<T, ChatError> {
    let client = match slot.take() {
        Some(client) => client,
        None => open()?,
    };
    let done = act(&client)?;
    *slot = Some(client);
    Ok(done)
}

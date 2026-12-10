use std::path::Path;

use rollive_setup::{Platform, PlatformCategory, Privacy, YoutubeOptions};

use crate::account::Account;
use crate::error::BroadcastError;
use crate::live_status::LiveStatus;
use crate::session::Session;
use crate::{kick, twitch, youtube};

/// A platform account reached with its OAuth token.
#[derive(Debug)]
pub struct Api {
    platform: Platform,
    session: Session,
}

impl Api {
    pub fn new(platform: Platform, client_id: &str, token: &str) -> Result<Self, BroadcastError> {
        let base = match platform {
            Platform::Twitch => twitch::API,
            Platform::Youtube => youtube::API,
            Platform::Kick => kick::API,
            Platform::Custom => return Err(BroadcastError::Unsupported),
        };
        Ok(Self::at(platform, base, client_id, token))
    }

    /// Same as `new` against another base URL.
    pub fn at(platform: Platform, base: &str, client_id: &str, token: &str) -> Self {
        Self {
            platform,
            session: Session::new(base, client_id, token),
        }
    }

    pub fn account(&self) -> Result<Account, BroadcastError> {
        match self.platform {
            Platform::Twitch => twitch::account(&self.session),
            Platform::Youtube => youtube::account(&self.session),
            Platform::Kick => kick::account(&self.session),
            Platform::Custom => Err(BroadcastError::Unsupported),
        }
    }

    pub fn categories(&self, query: &str) -> Result<Vec<PlatformCategory>, BroadcastError> {
        let found = match self.platform {
            Platform::Twitch => twitch::categories(&self.session, query),
            Platform::Youtube => youtube::categories(&self.session, query),
            Platform::Kick => kick::categories(&self.session, query),
            Platform::Custom => Err(BroadcastError::Unsupported),
        }?;
        Ok(found
            .into_iter()
            .map(|(id, name)| PlatformCategory {
                platform: self.platform,
                id,
                name,
            })
            .collect())
    }

    /// Announces a stream about to start. YouTube needs a broadcast per stream, whose id comes
    /// back for later `update` calls.
    pub fn start(
        &self,
        title: &str,
        category: Option<&str>,
        privacy: Privacy,
        options: &YoutubeOptions,
    ) -> Result<Option<String>, BroadcastError> {
        if self.platform == Platform::Youtube {
            return youtube::start(&self.session, title, category, privacy, options).map(Some);
        }
        self.update(None, title, category).map(|()| None)
    }

    /// Puts a YouTube broadcast on air; see `youtube::go_live` for why callers retry.
    pub fn go_live(&self, broadcast: &str) -> Result<(), BroadcastError> {
        if self.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported);
        }
        youtube::go_live(&self.session, broadcast)
    }

    /// What the platform reports about the account's stream; YouTube needs the broadcast id.
    pub fn live(&self, broadcast: Option<&str>) -> Result<LiveStatus, BroadcastError> {
        match self.platform {
            Platform::Twitch => twitch::live(&self.session),
            Platform::Kick => kick::live(&self.session),
            Platform::Youtube => match broadcast {
                Some(id) => youtube::live(&self.session, id),
                None => Ok(LiveStatus::on_air(false, None)),
            },
            Platform::Custom => Err(BroadcastError::Unsupported),
        }
    }

    pub fn set_thumbnail(&self, broadcast: &str, path: &Path) -> Result<(), BroadcastError> {
        if self.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported);
        }
        youtube::thumbnail(&self.session, broadcast, path)
    }

    /// Closes a YouTube broadcast that went on air; see `youtube::end`.
    pub fn end(&self, broadcast: &str) -> Result<(), BroadcastError> {
        if self.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported);
        }
        youtube::end(&self.session, broadcast)
    }

    /// Moves a YouTube broadcast to testing; see `youtube::preview` for why callers retry.
    pub fn preview(&self, broadcast: &str) -> Result<(), BroadcastError> {
        if self.platform != Platform::Youtube {
            return Err(BroadcastError::Unsupported);
        }
        youtube::preview(&self.session, broadcast)
    }

    pub fn update(
        &self,
        broadcast: Option<&str>,
        title: &str,
        category: Option<&str>,
    ) -> Result<(), BroadcastError> {
        match self.platform {
            Platform::Twitch => twitch::update(&self.session, title, category),
            Platform::Youtube => youtube::update(
                &self.session,
                broadcast.ok_or(BroadcastError::Missing("broadcast"))?,
                title,
                category,
            ),
            Platform::Kick => kick::update(&self.session, title, category),
            Platform::Custom => Err(BroadcastError::Unsupported),
        }
    }
}

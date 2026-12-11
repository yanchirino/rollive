use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use rollive_broadcast::BroadcastError;
use rollive_chat::kick::KickChat;
use rollive_chat::twitch::{BadgeImages, TwitchChat};
use rollive_chat::youtube::YoutubeChat;
use rollive_chat::{ChatError, ChatReach, ChatUpdate};
use rollive_setup::Platform;

use super::actions::helix;
use super::endpoints::Endpoints;
use super::readers::ChatTarget;

const RETRY: Duration = Duration::from_secs(5);

/// Reads one chat on its own thread into `updates`, reconnecting until dropped.
#[derive(Debug)]
pub struct Reader {
    stop: Arc<AtomicBool>,
}

impl Reader {
    pub fn start(
        endpoints: Endpoints,
        target: ChatTarget,
        token_of: impl Fn(Platform) -> String + Send + 'static,
        renew: impl Fn(Platform) -> Option<String> + Send + 'static,
        sender: Sender<ChatUpdate>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                let session = Session {
                    platform: target.platform,
                    sender: &sender,
                    stop: &stopped,
                };
                let ended = match target.platform {
                    Platform::Twitch => session.twitch(&endpoints, &target, &token_of),
                    Platform::Kick => session.kick(&endpoints, &target.channel),
                    Platform::Youtube => session.youtube(&endpoints, &token_of, &renew),
                    Platform::Custom => return,
                };
                if ended {
                    return;
                }
                thread::sleep(RETRY);
            }
        });
        Self { stop }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// One connection attempt; each method returns `true` when the reader should stop for good.
struct Session<'a> {
    platform: Platform,
    sender: &'a Sender<ChatUpdate>,
    stop: &'a AtomicBool,
}

impl Session<'_> {
    fn forward(&self, batch: Result<Vec<ChatUpdate>, ChatError>) -> Option<bool> {
        let batch = self.connected(batch)?;
        // Checked before sending: the channel outlives this reader once it is unfollowed.
        if self.stop.load(Ordering::Relaxed) {
            return Some(true);
        }
        Some(batch.into_iter().any(|u| self.sender.send(u).is_err()))
    }

    fn connected<T>(&self, result: Result<T, ChatError>) -> Option<T> {
        result
            .inspect_err(|error| {
                // Normal states before the platform marks a broadcast live and after it ends;
                // reconnecting waits for the next one.
                if matches!(error, ChatError::NoLiveChat | ChatError::Ended) {
                    tracing::debug!(platform = ?self.platform, %error);
                } else {
                    tracing::warn!(platform = ?self.platform, %error, "chat unavailable");
                }
            })
            .ok()
    }

    fn twitch(
        &self,
        endpoints: &Endpoints,
        target: &ChatTarget,
        token_of: &impl Fn(Platform) -> String,
    ) -> bool {
        let connected = TwitchChat::connect(&endpoints.twitch_irc, &target.channel, None);
        let Some(chat) = self.connected(connected) else {
            return false;
        };
        let mut chat =
            chat.with_badges(badge_images(endpoints, target, &token_of(Platform::Twitch)));
        self.pump(|| chat.read())
    }

    fn kick(&self, endpoints: &Endpoints, slug: &str) -> bool {
        let connected = KickChat::connect(&endpoints.kick_pusher, &endpoints.kick_site, slug);
        let Some(mut chat) = self.connected(connected) else {
            return false;
        };
        self.pump(|| chat.read())
    }

    fn youtube(
        &self,
        endpoints: &Endpoints,
        token_of: &impl Fn(Platform) -> String,
        renew: &impl Fn(Platform) -> Option<String>,
    ) -> bool {
        let token = token_of(Platform::Youtube);
        if token.is_empty() {
            tracing::debug!(platform = ?self.platform, "no account connected");
            return false;
        }
        let connected = match YoutubeChat::connect(&endpoints.youtube, &token) {
            Err(ChatError::Api(BroadcastError::Unauthorized)) => match renew(Platform::Youtube) {
                Some(token) => YoutubeChat::connect(&endpoints.youtube, &token),
                None => Err(ChatError::Api(BroadcastError::Unauthorized)),
            },
            other => other,
        };
        self.reach(match &connected {
            Ok(_) => ChatReach::Open,
            Err(ChatError::Api(BroadcastError::Unauthorized)) => ChatReach::Expired,
            Err(_) => ChatReach::NotLive,
        });
        let Some(mut chat) = self.connected(connected) else {
            return false;
        };
        let stopped = self.pump(|| chat.read());
        if !stopped {
            self.reach(ChatReach::NotLive);
        }
        stopped
    }

    fn reach(&self, reach: ChatReach) {
        let platform = self.platform;
        let _ = self.sender.send(ChatUpdate::Reach { platform, reach });
    }

    fn pump(&self, mut read: impl FnMut() -> Result<Vec<ChatUpdate>, ChatError>) -> bool {
        loop {
            match self.forward(read()) {
                Some(true) => return true,
                Some(false) => {}
                None => return false,
            }
        }
    }
}

/// Badge images need a Helix token; without an account, badges show as icons.
fn badge_images(endpoints: &Endpoints, target: &ChatTarget, token: &str) -> BadgeImages {
    if token.is_empty() {
        return BadgeImages::default();
    }
    helix(endpoints, target, token)
        .and_then(|helix| helix.badge_images())
        .inspect_err(|error| tracing::debug!(%error, "twitch badges unavailable"))
        .unwrap_or_default()
}

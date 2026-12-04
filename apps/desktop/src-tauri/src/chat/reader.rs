use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use rollive_chat::kick::KickChat;
use rollive_chat::twitch::TwitchChat;
use rollive_chat::youtube::YoutubeChat;
use rollive_chat::{ChatError, ChatUpdate};
use rollive_setup::Platform;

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
        sender: Sender<ChatUpdate>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        thread::spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                let session = Session {
                    sender: &sender,
                    stop: &stopped,
                };
                let ended = match target.platform {
                    Platform::Twitch => session.twitch(&endpoints, &target.channel),
                    Platform::Kick => session.kick(&endpoints, &target.channel),
                    Platform::Youtube => session.youtube(&endpoints, &token_of(Platform::Youtube)),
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
    sender: &'a Sender<ChatUpdate>,
    stop: &'a AtomicBool,
}

impl Session<'_> {
    fn forward(&self, batch: Result<Vec<ChatUpdate>, ChatError>) -> Option<bool> {
        let batch = batch.ok()?;
        // Checked before sending: the channel outlives this reader once it is unfollowed.
        if self.stop.load(Ordering::Relaxed) {
            return Some(true);
        }
        Some(batch.into_iter().any(|u| self.sender.send(u).is_err()))
    }

    fn twitch(&self, endpoints: &Endpoints, channel: &str) -> bool {
        let Ok(mut chat) = TwitchChat::connect(&endpoints.twitch_irc, channel, None) else {
            return false;
        };
        self.pump(|| chat.read())
    }

    fn kick(&self, endpoints: &Endpoints, slug: &str) -> bool {
        let connected = KickChat::connect(&endpoints.kick_pusher, &endpoints.kick_site, slug);
        let Ok(mut chat) = connected else {
            return false;
        };
        self.pump(|| chat.read())
    }

    fn youtube(&self, endpoints: &Endpoints, token: &str) -> bool {
        if token.is_empty() {
            return false;
        }
        let Ok(mut chat) = YoutubeChat::connect(&endpoints.youtube, token) else {
            return false;
        };
        loop {
            let polled = chat.poll();
            let wait = polled.as_ref().map(|(_, wait)| *wait).ok();
            match self.forward(polled.map(|(updates, _)| updates)) {
                Some(true) => return true,
                Some(false) => thread::sleep(wait.unwrap_or(RETRY)),
                None => return false,
            }
        }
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

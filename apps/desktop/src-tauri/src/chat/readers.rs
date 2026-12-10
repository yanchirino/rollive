use std::collections::HashMap;
use std::sync::mpsc::Sender;

use rollive_chat::ChatUpdate;
use rollive_setup::{Destination, Platform};

use super::endpoints::Endpoints;
use super::reader::Reader;

/// A chat the panel should follow.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChatTarget {
    pub platform: Platform,
    pub channel: String,
}

/// Streamed destinations whose chat Rollive can read: YouTube follows the account's live
/// broadcast, Twitch and Kick need a channel.
pub fn chat_targets(streamed: &[Destination]) -> Vec<ChatTarget> {
    streamed
        .iter()
        .filter(|d| match d.platform {
            Platform::Youtube => true,
            Platform::Twitch | Platform::Kick => !d.channel.trim().is_empty(),
            Platform::Custom => false,
        })
        .map(|d| ChatTarget {
            platform: d.platform,
            channel: d.channel.trim().to_ascii_lowercase(),
        })
        .collect()
}

/// One reader per followed chat, started and stopped as the setup changes, all sending to one
/// channel.
#[derive(Debug)]
pub struct Readers {
    running: HashMap<ChatTarget, Reader>,
    updates: Sender<ChatUpdate>,
}

impl Readers {
    pub fn new(updates: Sender<ChatUpdate>) -> Self {
        Self {
            running: HashMap::new(),
            updates,
        }
    }

    pub fn sync(
        &mut self,
        targets: &[ChatTarget],
        endpoints: &Endpoints,
        token_of: &(impl Fn(Platform) -> String + Clone + Send + 'static),
        renew: &(impl Fn(Platform) -> Option<String> + Clone + Send + 'static),
    ) {
        self.running.retain(|target, _| targets.contains(target));
        for target in targets {
            self.running.entry(target.clone()).or_insert_with(|| {
                Reader::start(
                    endpoints.clone(),
                    target.clone(),
                    token_of.clone(),
                    renew.clone(),
                    self.updates.clone(),
                )
            });
        }
    }
}

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use rollive_chat::{ChatMessage, ChatUpdate};
use rollive_setup::Platform;

use super::featured_state::FeaturedState;

/// Chat messages picked to show on screen, one at a time in the order they were picked.
#[derive(Debug, Default)]
pub struct FeaturedQueue {
    current: Option<(ChatMessage, Instant)>,
    waiting: VecDeque<ChatMessage>,
}

impl FeaturedQueue {
    /// Queues `message`, on screen at once when nothing is; `false` when already picked.
    pub fn feature(&mut self, message: ChatMessage, now: Instant) -> bool {
        if self.holds(message.platform, &message.id) {
            return false;
        }
        if self.current.is_none() {
            self.current = Some((message, now));
        } else {
            self.waiting.push_back(message);
        }
        true
    }

    /// Takes the message off screen or out of the queue; the next one shows in its place.
    pub fn withdraw(&mut self, platform: Platform, id: &str, now: Instant) -> bool {
        let before = self.len();
        self.retain(|m| !(m.platform == platform && m.id == id), now);
        self.len() != before
    }

    pub fn skip(&mut self, now: Instant) -> bool {
        if self.current.is_none() {
            return false;
        }
        self.current = self.waiting.pop_front().map(|m| (m, now));
        true
    }

    pub fn clear(&mut self) -> bool {
        let had = self.len() > 0;
        self.current = None;
        self.waiting.clear();
        had
    }

    /// Moves on once the message on screen has shown for `duration`.
    pub fn tick(&mut self, now: Instant, duration: Option<Duration>) -> bool {
        let expired = matches!(
            (&self.current, duration),
            (Some((_, since)), Some(duration)) if now.duration_since(*since) >= duration
        );
        expired && self.skip(now)
    }

    /// Drops deleted messages and those of timed-out or banned authors.
    pub fn apply(&mut self, update: &ChatUpdate, now: Instant) -> bool {
        let before = self.len();
        match update {
            ChatUpdate::Deleted { platform, id } => {
                self.retain(|m| !(m.platform == *platform && m.id == *id), now);
            }
            ChatUpdate::Cleared { platform, author } => {
                self.retain(|m| !(m.platform == *platform && m.author == *author), now);
            }
            _ => {}
        }
        self.len() != before
    }

    pub fn state(&self, now: Instant, duration: Option<Duration>) -> FeaturedState {
        FeaturedState {
            current: self.current.as_ref().map(|(m, _)| m.clone()),
            waiting: self.waiting.iter().cloned().collect(),
            remaining_ms: self.current.as_ref().zip(duration).map(|((_, since), d)| {
                u64::try_from(d.saturating_sub(now.duration_since(*since)).as_millis())
                    .unwrap_or(u64::MAX)
            }),
        }
    }

    fn holds(&self, platform: Platform, id: &str) -> bool {
        let same = |m: &ChatMessage| m.platform == platform && m.id == id;
        self.current.as_ref().is_some_and(|(m, _)| same(m)) || self.waiting.iter().any(same)
    }

    fn len(&self) -> usize {
        usize::from(self.current.is_some()) + self.waiting.len()
    }

    fn retain(&mut self, keep: impl Fn(&ChatMessage) -> bool, now: Instant) {
        self.waiting.retain(&keep);
        if self.current.as_ref().is_some_and(|(m, _)| !keep(m)) {
            self.current = self.waiting.pop_front().map(|m| (m, now));
        }
    }
}

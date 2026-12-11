use std::collections::VecDeque;
use std::sync::Mutex;

use rollive_chat::{ChatMessage, ChatReach, ChatUpdate};
use rollive_setup::Platform;
use tauri::{AppHandle, Emitter, Manager};

use crate::shared::{AppEvent, lock};

/// Lines kept for a webview that reloads mid-stream; matches the panel's own limit.
const KEPT: usize = 500;

/// The chat as the panel shows it, so a reloaded webview starts where it was.
#[derive(Debug, Default)]
pub struct ChatHistory {
    lines: VecDeque<ChatMessage>,
    reach: Vec<(Platform, ChatReach)>,
}

pub type HistoryState = Mutex<ChatHistory>;

impl ChatHistory {
    pub fn apply(&mut self, update: &ChatUpdate) {
        match update {
            ChatUpdate::Message(message) => {
                let same = |m: &ChatMessage| m.platform == message.platform && m.id == message.id;
                if let Some(kept) = self.lines.iter_mut().find(|m| same(m)) {
                    *kept = message.clone();
                } else {
                    self.lines.push_back(message.clone());
                    if self.lines.len() > KEPT {
                        self.lines.pop_front();
                    }
                }
            }
            ChatUpdate::Deleted { platform, id } => {
                self.lines
                    .retain(|m| !(m.platform == *platform && m.id == *id));
            }
            ChatUpdate::Cleared { platform, author } => {
                self.lines
                    .retain(|m| !(m.platform == *platform && m.author == *author));
            }
            ChatUpdate::MembersOnly { .. } => {}
            ChatUpdate::Reach { platform, reach } => {
                self.reach.retain(|(p, _)| p != platform);
                self.reach.push((*platform, *reach));
            }
        }
    }

    /// YouTube's chat is closed until its reader finds a live broadcast.
    pub fn reach(&self, platform: Platform) -> ChatReach {
        self.reach.iter().find(|(p, _)| *p == platform).map_or(
            if platform == Platform::Youtube {
                ChatReach::NotLive
            } else {
                ChatReach::Open
            },
            |(_, reach)| *reach,
        )
    }

    pub fn messages(&self) -> Vec<ChatMessage> {
        self.lines.iter().cloned().collect()
    }

    /// The author's lines still shown, for platforms that keep them after a timeout or ban.
    pub fn by_author(&self, platform: Platform, author_id: &str) -> Vec<ChatMessage> {
        self.lines
            .iter()
            .filter(|m| m.platform == platform && m.author_id == author_id)
            .cloned()
            .collect()
    }
}

/// Records an update and hands it to the webview.
pub fn publish(app: &AppHandle, update: ChatUpdate) {
    lock(&app.state::<HistoryState>()).apply(&update);
    crate::chat_overlay::on_chat_update(app, &update);
    let _ = app.emit(AppEvent::ChatUpdate.name(), update);
}

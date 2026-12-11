use std::collections::VecDeque;
use std::sync::Mutex;

use rollive_chat::{ChatMessage, ChatUpdate};
use rollive_setup::Platform;
use tauri::{AppHandle, Emitter, Manager};

use crate::shared::{AppEvent, lock};

/// Lines kept for a webview that reloads mid-stream; matches the panel's own limit.
const KEPT: usize = 500;

/// The chat as the panel shows it, so a reloaded webview starts where it was.
#[derive(Debug, Default)]
pub struct ChatHistory(VecDeque<ChatMessage>);

pub type HistoryState = Mutex<ChatHistory>;

impl ChatHistory {
    pub fn apply(&mut self, update: &ChatUpdate) {
        match update {
            ChatUpdate::Message(message) => {
                let same = |m: &ChatMessage| m.platform == message.platform && m.id == message.id;
                if let Some(kept) = self.0.iter_mut().find(|m| same(m)) {
                    *kept = message.clone();
                } else {
                    self.0.push_back(message.clone());
                    if self.0.len() > KEPT {
                        self.0.pop_front();
                    }
                }
            }
            ChatUpdate::Deleted { platform, id } => {
                self.0.retain(|m| !(m.platform == *platform && m.id == *id));
            }
            ChatUpdate::Cleared { platform, author } => {
                self.0
                    .retain(|m| !(m.platform == *platform && m.author == *author));
            }
            ChatUpdate::MembersOnly { .. } => {}
        }
    }

    pub fn messages(&self) -> Vec<ChatMessage> {
        self.0.iter().cloned().collect()
    }

    /// The author's lines still shown, for platforms that keep them after a timeout or ban.
    pub fn by_author(&self, platform: Platform, author_id: &str) -> Vec<ChatMessage> {
        self.0
            .iter()
            .filter(|m| m.platform == platform && m.author_id == author_id)
            .cloned()
            .collect()
    }
}

/// Records an update and hands it to the webview.
pub fn publish(app: &AppHandle, update: ChatUpdate) {
    lock(&app.state::<HistoryState>()).apply(&update);
    let _ = app.emit(AppEvent::ChatUpdate.name(), update);
}

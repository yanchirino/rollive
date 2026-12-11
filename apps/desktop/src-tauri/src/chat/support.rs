use std::sync::Mutex;

use rollive_chat::ChatUpdate;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

use super::actions::ChatActions;
use super::endpoints::Endpoints;
use super::history::{HistoryState, publish};
use super::readers::{ChatTarget, chat_targets};
use crate::accounts::account_token;
use crate::setups::support::SetupState;
use crate::shared::lock;

pub type ActionsState = Mutex<ChatActions>;

pub(crate) fn targets(setups: &SetupState, platform: Platform) -> Vec<ChatTarget> {
    let streamed = lock(setups).streamed();
    chat_targets(&streamed)
        .into_iter()
        .filter(|t| t.platform == platform)
        .collect()
}

/// Removes a timed-out or banned author's lines. Twitch and Kick clear them on the platform
/// themselves; YouTube keeps them visible to viewers, so they are deleted there one by one.
pub(crate) fn clear_author(
    app: &AppHandle,
    actions: &mut ChatActions,
    target: &ChatTarget,
    author_id: &str,
) {
    let shown = lock(&app.state::<HistoryState>()).by_author(target.platform, author_id);
    let Some(author) = shown.first().map(|m| m.author.clone()) else {
        return;
    };
    if target.platform == Platform::Youtube {
        let token = account_token(target.platform);
        for message in &shown {
            if let Err(error) = actions.delete(&Endpoints::live(), target, &token, &message.id) {
                tracing::warn!(%error, "chat line not removed");
            }
        }
    }
    publish(
        app,
        ChatUpdate::Cleared {
            platform: target.platform,
            author,
        },
    );
}

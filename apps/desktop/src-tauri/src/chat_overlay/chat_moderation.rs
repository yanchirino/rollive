use std::time::Instant;

use rollive_chat::ChatUpdate;
use tauri::{AppHandle, Manager};

use super::overlay_draw::{FeaturedQueueState, draw_all, featured_changed};
use crate::shared::lock;

/// Keeps the chat sources in step with a chat update and drops what it removes from the queue.
pub fn on_chat_update(app: &AppHandle, update: &ChatUpdate) {
    if lock(&app.state::<FeaturedQueueState>()).apply(update, Instant::now()) {
        featured_changed(app);
    } else if matches!(
        update,
        ChatUpdate::Message(_) | ChatUpdate::Deleted { .. } | ChatUpdate::Cleared { .. }
    ) {
        draw_all(app);
    }
}

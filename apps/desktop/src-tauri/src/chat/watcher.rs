use std::sync::mpsc;
use std::thread;

use tauri::{AppHandle, Emitter, Manager};

use super::endpoints::Endpoints;
use super::readers::{Readers, chat_targets};
use crate::accounts::{account_token, renew_token};
use crate::setups::SetupFeed;
use crate::shared::AppEvent;

/// Follows the chats of the active setup's destinations and forwards updates to the webview.
pub fn start(app: &AppHandle) {
    let (updates, received) = mpsc::channel();
    let forwarder = app.clone();
    thread::spawn(move || {
        for update in received {
            let _ = forwarder.emit(AppEvent::ChatUpdate.name(), update);
        }
    });
    let feed = app.state::<SetupFeed>().inner().clone();
    let (notify, changes) = mpsc::channel();
    feed.subscribe(notify);
    thread::spawn(move || {
        let mut readers = Readers::new(updates);
        let endpoints = Endpoints::live();
        loop {
            let (setup, prefs) = feed.snapshot();
            let streamed = setup.map_or_else(Vec::new, |s| s.streamed(&prefs.destinations));
            readers.sync(
                &chat_targets(&streamed),
                &endpoints,
                &account_token,
                &|platform| renew_token(platform).map(|t| t.access_token),
            );
            if changes.recv().is_err() {
                return;
            }
            changes.try_iter().for_each(drop);
        }
    });
}

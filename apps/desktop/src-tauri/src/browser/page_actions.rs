use std::thread;

use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::browser_hub::BrowserHub;
use super::page_call::PageCall;
use super::page_reply::PageReply;
use crate::chat_overlay;
use crate::remote;

/// Serves the calls pages make through their script bridge for as long as the app runs.
pub fn watch(app: AppHandle) {
    thread::spawn(move || {
        let pages = app.state::<BrowserHub>().inner().clone();
        while let Some(requests) = pages.next_requests() {
            if requests.is_empty() {
                continue;
            }
            let state = remote::current(&app);
            for (source, request) in requests {
                if request.call == PageCall::OverlayReady {
                    chat_overlay::draw_source(&app, source);
                    continue;
                }
                let answer = match PageReply::to(&request.call, &state) {
                    PageReply::Answer(value) => value,
                    PageReply::Act(action) => Value::Bool(remote::run_action(&app, action).is_ok()),
                };
                pages.answer(source, request.id, &answer);
            }
        }
    });
}

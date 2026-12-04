#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_scene::{BrowserEvent, SourceId};
use tauri::State;

use super::browser_hub::BrowserHub;

#[tauri::command]
pub fn browser_available() -> bool {
    BrowserHub::available()
}

#[tauri::command]
pub fn browser_refresh(browser: State<'_, BrowserHub>, source: SourceId) {
    browser.refresh(source);
}

#[tauri::command]
pub fn browser_interact(browser: State<'_, BrowserHub>, source: SourceId, event: BrowserEvent) {
    browser.interact(source, &event);
}

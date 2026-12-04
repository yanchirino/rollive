#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::time::Instant;

use rollive_scene::{MediaCommand, MediaStatus, SourceId};
use rollive_setup::SourceHotkey;
use tauri::State;

use super::media_hub::MediaHub;

#[tauri::command]
pub fn media_play_pause(media: State<'_, MediaHub>, source: SourceId, pause: bool) {
    let command = if pause {
        MediaCommand::Pause
    } else {
        MediaCommand::Play
    };
    media.command(source, command, Instant::now());
}

#[tauri::command]
pub fn media_restart(media: State<'_, MediaHub>, source: SourceId) {
    media.command(source, MediaCommand::Restart, Instant::now());
}

#[tauri::command]
pub fn media_stop(media: State<'_, MediaHub>, source: SourceId) {
    media.command(source, MediaCommand::Stop, Instant::now());
}

#[tauri::command]
pub fn media_seek(media: State<'_, MediaHub>, source: SourceId, ms: u64) {
    media.command(source, MediaCommand::Seek { ms }, Instant::now());
}

#[tauri::command]
pub fn media_next(media: State<'_, MediaHub>, source: SourceId) {
    media.command(source, MediaCommand::Next, Instant::now());
}

#[tauri::command]
pub fn media_previous(media: State<'_, MediaHub>, source: SourceId) {
    media.command(source, MediaCommand::Previous, Instant::now());
}

#[tauri::command]
pub fn media_hotkey(media: State<'_, MediaHub>, source: SourceId, action: SourceHotkey) {
    media.hotkey(source, action, Instant::now());
}

#[tauri::command]
pub fn media_statuses(media: State<'_, MediaHub>) -> Vec<MediaStatus> {
    media.statuses(Instant::now())
}

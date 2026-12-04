#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_scene::SourceId;
use tauri::State;

use super::push::Push;
use super::talk_handle::TalkHandle;

#[tauri::command]
pub fn set_push(talk: State<'_, TalkHandle>, push: Push, source: Option<SourceId>, held: bool) {
    talk.set(push, source, held);
}

#[tauri::command]
pub fn nvidia_audio_available() -> bool {
    rollive_audio::nvidia_audio_available()
}

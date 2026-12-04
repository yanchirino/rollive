#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::sync::Mutex;

use rollive_setup::Platform;
use tauri::State;

use super::actions::ChatActions;
use super::endpoints::Endpoints;
use super::readers::{ChatTarget, chat_targets};
use crate::accounts::{account_token, has_account};
use crate::setups::commands::SetupState;
use crate::shared::lock;

pub type ActionsState = Mutex<ChatActions>;

#[tauri::command]
pub fn chat_accounts() -> Vec<Platform> {
    Platform::with_accounts()
        .into_iter()
        .filter(|p| has_account(*p))
        .collect()
}

fn targets(setups: &SetupState, platform: Platform) -> Vec<ChatTarget> {
    let streamed = lock(setups).streamed();
    chat_targets(&streamed)
        .into_iter()
        .filter(|t| t.platform == platform)
        .collect()
}

/// Posts `text` to the chat of every followed destination on `platforms`.
#[tauri::command]
pub fn send_chat(
    setups: State<'_, SetupState>,
    actions: State<'_, ActionsState>,
    text: String,
    platforms: Vec<Platform>,
) -> Result<(), String> {
    let mut actions = lock(&actions);
    for platform in platforms {
        for target in targets(&setups, platform) {
            actions
                .send(&Endpoints::live(), &target, &account_token(platform), &text)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn delete_chat_message(
    setups: State<'_, SetupState>,
    actions: State<'_, ActionsState>,
    platform: Platform,
    id: String,
) -> Result<(), String> {
    let mut actions = lock(&actions);
    for target in targets(&setups, platform) {
        actions
            .delete(&Endpoints::live(), &target, &account_token(platform), &id)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn timeout_chat_user(
    setups: State<'_, SetupState>,
    actions: State<'_, ActionsState>,
    platform: Platform,
    author_id: String,
) -> Result<(), String> {
    let mut actions = lock(&actions);
    for target in targets(&setups, platform) {
        actions
            .timeout(
                &Endpoints::live(),
                &target,
                &account_token(platform),
                &author_id,
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

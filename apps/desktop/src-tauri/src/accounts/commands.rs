#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use rollive_auth::{Provider, authorize};
use rollive_setup::{AppPrefs, Platform, PlatformCategory};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::broadcast_state::BroadcastState;
use super::credentials::{forget_tokens, has_account, store_token};
use super::link_account::{link_account, unlink_account};
use super::platform_api::with_api;
use crate::keychain::Keychain;
use crate::setups::commands::SetupState;
use crate::shared::lock;

/// Platforms this build can sign in to; the others connect with a pasted stream key.
#[tauri::command]
pub fn oauth_platforms() -> Vec<Platform> {
    Platform::with_accounts()
        .into_iter()
        .filter(|p| Provider::of(*p).is_some_and(|provider| provider.client_id.is_some()))
        .collect()
}

/// Signs in with the platform, then makes its shared destination stream with the account's key.
#[tauri::command(async)]
pub fn connect_account(
    app: AppHandle,
    setups: State<'_, SetupState>,
    platform: Platform,
) -> Result<AppPrefs, String> {
    let provider = Provider::of(platform).ok_or("platform has no account")?;
    let token = authorize(&provider, |url| {
        let _ = app.opener().open_url(url, None::<&str>);
    })
    .map_err(|e| e.to_string())?;
    store_token(platform, &token).map_err(|e| e.to_string())?;
    let account = with_api(platform, rollive_broadcast::Api::account).map_err(|e| e.to_string())?;
    let mut service = lock(&setups);
    let mut destinations = service.prefs().destinations.clone();
    let id = link_account(&mut destinations, platform, &account);
    Keychain
        .set_key(id, &account.key)
        .map_err(|e| e.to_string())?;
    service
        .set_app_destinations(destinations)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn disconnect_account(
    setups: State<'_, SetupState>,
    platform: Platform,
) -> Result<AppPrefs, String> {
    forget_tokens(platform).map_err(|e| e.to_string())?;
    let mut service = lock(&setups);
    let mut destinations = service.prefs().destinations.clone();
    for id in unlink_account(&mut destinations, platform) {
        Keychain.set_key(id, "").map_err(|e| e.to_string())?;
    }
    service
        .set_app_destinations(destinations)
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn search_categories(
    platform: Platform,
    query: String,
) -> Result<Vec<PlatformCategory>, String> {
    with_api(platform, |api| api.categories(&query)).map_err(|e| e.to_string())
}

/// Sends the setup's title and categories to every streamed account; the platforms that failed
/// come back so their rows can warn. The first call of a stream creates its YouTube broadcast.
#[tauri::command(async)]
pub fn apply_broadcast(
    setups: State<'_, SetupState>,
    broadcast: State<'_, BroadcastState>,
) -> Vec<Platform> {
    let (info, streamed) = {
        let service = lock(&setups);
        let info = service
            .active()
            .map_or_else(Default::default, |s| s.broadcast.clone());
        (info, service.streamed())
    };
    let mut youtube = lock(&broadcast);
    let mut failed = Vec::new();
    for platform in streamed.iter().map(|d| d.platform) {
        if !has_account(platform) {
            continue;
        }
        let category = info.category(platform).map(|c| c.id.as_str());
        let result = with_api(platform, |api| match youtube.as_deref() {
            Some(id) if platform == Platform::Youtube => {
                api.update(Some(id), &info.title, category).map(|()| None)
            }
            _ => api.start(&info.title, category, info.privacy),
        });
        match result {
            Ok(Some(id)) => *youtube = Some(id),
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(?platform, %error, "broadcast info not applied");
                failed.push(platform);
            }
        }
    }
    failed
}

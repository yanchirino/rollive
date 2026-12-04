#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::time::Instant;

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::UpdaterExt;

use super::pending_update::PendingUpdate;
use super::progress_throttle::ProgressThrottle;
use super::update_info::UpdateInfo;
use super::update_overview::UpdateOverview;
use super::update_status::UpdateStatus;
use super::updater_key::{is_configured, updater_pubkey};
use crate::shared::AppEvent;

const NOTHING_TO_INSTALL: &str = "no update to install";
const CANCELLED: &str = "update download cancelled";

fn configured(app: &AppHandle) -> bool {
    is_configured(updater_pubkey(app.config()))
}

#[tauri::command]
pub fn update_overview(app: AppHandle) -> UpdateOverview {
    UpdateOverview {
        current_version: app.package_info().version.to_string(),
        configured: configured(&app),
    }
}

/// Looks for a newer stable release and remembers it for `install_update`.
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<UpdateStatus, String> {
    if !configured(&app) {
        return Ok(UpdateStatus::Disabled);
    }
    let found = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(error) => Err(error),
    };
    match found {
        Ok(Some(update)) => {
            let info = UpdateInfo::new(
                &update.version,
                &update.current_version,
                update.body.as_deref(),
            );
            pending.set(Some(update));
            Ok(UpdateStatus::Available(info))
        }
        Ok(None) => {
            pending.set(None);
            Ok(UpdateStatus::UpToDate)
        }
        Err(error) => {
            tracing::warn!(%error, "update check failed");
            Ok(UpdateStatus::Failed)
        }
    }
}

/// Downloads and installs the update the last check found, reporting progress, then restarts.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<(), String> {
    let update = pending.get().ok_or(NOTHING_TO_INSTALL)?;
    let (done, finished) = tokio::sync::oneshot::channel();
    let events = app.clone();
    let download = tauri::async_runtime::spawn(async move {
        let mut throttle = ProgressThrottle::default();
        let installed = update
            .download_and_install(
                |bytes, total| {
                    if let Some(progress) = throttle.chunk(bytes, total, Instant::now()) {
                        let _ = events.emit(AppEvent::UpdateProgress.name(), progress);
                    }
                },
                || {},
            )
            .await;
        let _ = done.send(installed);
    });
    pending.start(download);
    match finished.await {
        Ok(Ok(())) => {
            tracing::info!("update installed, restarting");
            app.restart()
        }
        Ok(Err(error)) => {
            tracing::error!(%error, "update install failed");
            Err(error.to_string())
        }
        Err(_) => Err(CANCELLED.into()),
    }
}

#[tauri::command]
pub fn cancel_update(pending: State<'_, PendingUpdate>) {
    pending.cancel();
}

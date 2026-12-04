#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use super::handle::StreamingHandle;
use super::link_options::link_options;
use super::status::StreamingStatus;
use super::targets::stream_targets;
use crate::accounts::BroadcastState;
use crate::accounts::refresh_keys;
use crate::encoding::stream_request;
use crate::guests::sync_on_air;
use crate::keychain::Keychain;
use crate::setups::commands::SetupState;
use crate::shared::{AppEvent, lock};
use rollive_output::EncoderPool;
use rollive_setup::Setup;

const NO_DESTINATIONS: &str = "no enabled destinations";
const PUBLISH_INTERVAL: Duration = Duration::from_secs(1);

#[tauri::command(async)]
pub fn start_streaming(
    app: AppHandle,
    setups: State<'_, SetupState>,
    streaming: State<'_, StreamingHandle>,
    pool: State<'_, EncoderPool>,
    broadcast: State<'_, BroadcastState>,
) -> Result<StreamingStatus, String> {
    let (setup, streamed) = {
        let service = lock(&setups);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        (setup, service.streamed())
    };
    *lock(&broadcast) = None;
    refresh_keys(&streamed);
    let targets = stream_targets(&setup, &streamed, |id| Keychain.key(id));
    if targets.is_empty() {
        return Err(NO_DESTINATIONS.into());
    }
    let destinations = targets.len();
    let status = streaming
        .start(
            &pool,
            &stream_request(&setup, &streamed),
            targets,
            link_options(&setup.stream),
        )
        .inspect_err(|e| tracing::error!(error = %e, "streaming failed to start"))
        .map_err(|e| e.to_string())?;
    tracing::info!(destinations, "streaming started");
    sync_on_air(&app);
    let handle = streaming.inner().clone();
    thread::spawn(move || {
        while handle.is_active() {
            let _ = app.emit(AppEvent::StreamingStatus.name(), handle.status());
            thread::sleep(PUBLISH_INTERVAL);
        }
        let _ = app.emit(AppEvent::StreamingStatus.name(), handle.status());
        sync_on_air(&app);
    });
    Ok(status)
}

/// Saves which destinations the active setup streams to and, while live, opens or closes their
/// links without touching the others.
#[tauri::command(async)]
pub fn set_streamed_destinations(
    setups: State<'_, SetupState>,
    streaming: State<'_, StreamingHandle>,
    destinations: Vec<Uuid>,
) -> Result<Setup, String> {
    let mut service = lock(&setups);
    let setup = service
        .set_destinations(destinations)
        .map_err(|e| e.to_string())?;
    streaming.sync(stream_targets(&setup, &service.streamed(), |id| {
        Keychain.key(id)
    }));
    Ok(setup)
}

#[tauri::command(async)]
pub fn stop_streaming(app: AppHandle, streaming: State<'_, StreamingHandle>) -> StreamingStatus {
    tracing::info!("streaming stopped");
    let status = streaming.stop();
    sync_on_air(&app);
    status
}

#[tauri::command(async)]
pub fn streaming_status(streaming: State<'_, StreamingHandle>) -> StreamingStatus {
    streaming.status()
}

#[tauri::command(async)]
pub fn set_stream_key(id: Uuid, key: String) -> Result<(), String> {
    Keychain.set_key(id, &key).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn has_stream_key(id: Uuid) -> bool {
    !Keychain.key(id).is_empty()
}

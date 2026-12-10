use super::super::handle::StreamingHandle;
use super::super::link_options::link_options;
use super::super::status::StreamingStatus;
use super::super::targets::stream_targets;
use crate::accounts::BroadcastState;
use crate::accounts::refresh_keys;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::encoding::stream_request;
use crate::guests::sync_on_air;
use crate::keychain::Keychain;
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};
#[allow(unused_imports)]
use crate::streaming::support::{NO_DESTINATIONS, PUBLISH_INTERVAL};
use rollive_output::EncoderPool;
use std::thread;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug)]
pub struct StartStreaming;

impl Operation<AppHandle> for StartStreaming {
    const NAME: &'static str = "start_streaming";
    const DESCRIPTION: &'static str = "Goes live on the destinations chosen for the open setup.";
    type Args = NoArgs;
    type Output = StreamingStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<StreamingStatus, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<StreamingStatus, String> {
    let setups = app.state::<SetupState>();
    let streaming = app.state::<StreamingHandle>();
    let pool = app.state::<EncoderPool>();
    let broadcast = app.state::<BroadcastState>();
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

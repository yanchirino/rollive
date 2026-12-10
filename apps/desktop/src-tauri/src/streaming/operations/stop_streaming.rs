use super::super::handle::StreamingHandle;
use super::super::status::StreamingStatus;
use crate::accounts::{BroadcastState, with_api};
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::guests::sync_on_air;
use crate::shared::lock;
#[allow(unused_imports)]
use crate::streaming::support::*;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StopStreaming;

impl Operation<AppHandle> for StopStreaming {
    const NAME: &'static str = "stop_streaming";
    const DESCRIPTION: &'static str = "Ends the live stream on every destination.";
    type Args = NoArgs;
    type Output = StreamingStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<StreamingStatus, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> StreamingStatus {
    let streaming = app.state::<StreamingHandle>();
    tracing::info!("streaming stopped");
    let status = streaming.stop();
    sync_on_air(&app);
    if let Some(broadcast) = lock(&app.state::<BroadcastState>()).take() {
        std::thread::spawn(move || {
            if let Err(error) = with_api(Platform::Youtube, |api| api.end(&broadcast)) {
                tracing::warn!(%error, "broadcast not ended");
            }
        });
    }
    status
}

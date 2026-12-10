use super::super::handle::RecordingHandle;
use super::super::status::RecordingStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::publish;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StopRecording;

impl Operation<AppHandle> for StopRecording {
    const NAME: &'static str = "stop_recording";
    const DESCRIPTION: &'static str = "Stops the recording and finishes the file.";
    type Args = NoArgs;
    type Output = RecordingStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<RecordingStatus, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<RecordingStatus, String> {
    let recording = app.state::<RecordingHandle>();
    let (status, _) = recording
        .stop()
        .inspect_err(|e| tracing::error!(error = %e, "recording failed to stop"))
        .map_err(|e| e.to_string())?;
    tracing::info!("recording stopped");
    publish(&app, &status);
    Ok(status)
}

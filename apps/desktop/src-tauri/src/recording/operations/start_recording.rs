use super::super::active_recordings_dir::active_recordings_dir;
use super::super::handle::RecordingHandle;
use super::super::status::RecordingStatus;
use super::super::target::recording_job;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::publish;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_output::EncoderPool;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StartRecording;

impl Operation<AppHandle> for StartRecording {
    const NAME: &'static str = "start_recording";
    const DESCRIPTION: &'static str = "Starts recording the program to a file.";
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
    let setups = app.state::<SetupState>();
    let recording = app.state::<RecordingHandle>();
    let pool = app.state::<EncoderPool>();
    let (setup, dir) = {
        let service = lock(&setups);
        let setup = service.require_active().map_err(|e| e.to_string())?;
        let dir = active_recordings_dir(&app, &service).map_err(|e| e.to_string())?;
        (setup, dir)
    };
    let job = recording_job(&setup, &dir);
    let status = recording
        .start(&pool, job)
        .inspect_err(|e| tracing::error!(error = %e, "recording failed to start"))
        .map_err(|e| e.to_string())?;
    tracing::info!(setup = %setup.name, iso = setup.recording.iso, "recording started");
    publish(&app, &status);
    Ok(status)
}

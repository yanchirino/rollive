use super::super::handle::RecordingHandle;
use super::super::status::RecordingStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetRecordingStatus;

impl Operation<AppHandle> for GetRecordingStatus {
    const NAME: &'static str = "recording_status";
    const DESCRIPTION: &'static str =
        "Whether a recording is running or paused, its duration and file.";
    type Args = NoArgs;
    type Output = RecordingStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<RecordingStatus, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> RecordingStatus {
    let recording = app.state::<RecordingHandle>();
    recording.status()
}

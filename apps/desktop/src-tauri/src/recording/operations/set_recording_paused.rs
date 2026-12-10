use super::super::handle::RecordingHandle;
use super::super::status::RecordingStatus;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::publish;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetRecordingPausedArgs {
    pub paused: bool,
}

#[derive(Debug)]
pub struct SetRecordingPaused;

impl Operation<AppHandle> for SetRecordingPaused {
    const NAME: &'static str = "set_recording_paused";
    const DESCRIPTION: &'static str = "Pauses or resumes the running recording.";
    type Args = SetRecordingPausedArgs;
    type Output = RecordingStatus;

    fn run(
        app: &AppHandle,
        args: SetRecordingPausedArgs,
    ) -> std::result::Result<RecordingStatus, OperationError> {
        Ok(perform(app.clone(), args.paused))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, paused: bool) -> RecordingStatus {
    let recording = app.state::<RecordingHandle>();
    let status = recording.set_paused(paused);
    publish(&app, &status);
    status
}

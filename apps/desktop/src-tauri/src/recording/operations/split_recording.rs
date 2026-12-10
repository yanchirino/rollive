use super::super::handle::RecordingHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct SplitRecording;

impl Operation<AppHandle> for SplitRecording {
    const NAME: &'static str = "split_recording";
    const DESCRIPTION: &'static str =
        "Closes the current recording file and continues in a new one.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone());
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) {
    let recording = app.state::<RecordingHandle>();
    recording.split();
}

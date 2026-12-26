use super::super::handle::RecordingHandle;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::recording::support::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AddMarkerArgs {
    pub title: String,
}

#[derive(Debug)]
pub struct AddMarker;

impl Operation<AppHandle> for AddMarker {
    const NAME: &'static str = "add_marker";
    const DESCRIPTION: &'static str =
        "Adds a chapter marker at the current point of the recording.";
    type Args = AddMarkerArgs;
    type Output = ();

    fn run(app: &AppHandle, args: AddMarkerArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.title);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, title: String) {
    let recording = app.state::<RecordingHandle>();
    recording.mark(&title);
}

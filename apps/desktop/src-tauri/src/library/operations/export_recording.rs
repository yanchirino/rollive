use super::super::copy_recording::copy_recording;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::library::support::*;
use schemars::JsonSchema;
use serde::Deserialize;
use std::path::Path;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ExportRecordingArgs {
    pub path: String,
    pub destination: String,
}

#[derive(Debug)]
pub struct ExportRecording;

impl Operation<AppHandle> for ExportRecording {
    const NAME: &'static str = "export_recording";
    const DESCRIPTION: &'static str = "Copies a recording from the library to another file.";
    type Args = ExportRecordingArgs;
    type Output = ();

    fn run(_: &AppHandle, args: ExportRecordingArgs) -> std::result::Result<(), OperationError> {
        perform(args.path, args.destination).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(path: String, destination: String) -> Result<(), String> {
    copy_recording(Path::new(&path), Path::new(&destination)).map_err(|e| e.to_string())
}

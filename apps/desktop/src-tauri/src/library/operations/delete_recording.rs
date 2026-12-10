use super::super::recording_deletion::RecordingDeletion;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::library::support::*;
use schemars::JsonSchema;
use serde::Deserialize;
use std::fs;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DeleteRecordingArgs {
    pub info: RecordingDeletion,
}

#[derive(Debug)]
pub struct DeleteRecording;

impl Operation<AppHandle> for DeleteRecording {
    const NAME: &'static str = "delete_recording";
    const DESCRIPTION: &'static str = "Deletes a recording from the library.";
    type Args = DeleteRecordingArgs;
    type Output = ();

    fn run(_: &AppHandle, args: DeleteRecordingArgs) -> std::result::Result<(), OperationError> {
        perform(args.info).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(info: RecordingDeletion) -> Result<(), String> {
    match info.folder {
        Some(folder) => fs::remove_dir_all(folder),
        None => fs::remove_file(info.path),
    }
    .map_err(|e| e.to_string())
}

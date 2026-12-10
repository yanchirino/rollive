use super::super::preview_handle::PreviewHandle;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use rollive_scene::SourceId;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RestartCaptureArgs {
    pub source: SourceId,
}

#[derive(Debug)]
pub struct RestartCapture;

impl Operation<AppHandle> for RestartCapture {
    const NAME: &'static str = "restart_capture";
    const DESCRIPTION: &'static str =
        "Reopens the capture behind `source` after the system stopped it.";
    type Args = RestartCaptureArgs;
    type Output = ();

    fn run(app: &AppHandle, args: RestartCaptureArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId) {
    let preview = app.state::<PreviewHandle>();
    preview.request_restart(source);
}

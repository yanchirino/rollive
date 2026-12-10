use super::super::error::Result;
use super::super::windows;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::projector::commands::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CloseProjectorArgs {
    pub label: String,
}

#[derive(Debug)]
pub struct CloseProjector;

impl Operation<AppHandle> for CloseProjector {
    const NAME: &'static str = "close_projector";
    const DESCRIPTION: &'static str = "Closes a projector window by its label.";
    type Args = CloseProjectorArgs;
    type Output = ();

    fn run(app: &AppHandle, args: CloseProjectorArgs) -> std::result::Result<(), OperationError> {
        tauri::async_runtime::block_on(perform(app.clone(), args.label))
            .map_err(OperationError::failed)
    }
}

#[allow(
    clippy::unused_async,
    reason = "async commands run off the main thread, where closing a window can deadlock"
)]
#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle, label: String) -> Result<()> {
    windows::close(&app, &label)
}

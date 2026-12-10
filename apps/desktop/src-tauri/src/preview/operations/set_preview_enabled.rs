use super::super::preview_handle::PreviewHandle;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetPreviewEnabledArgs {
    pub enabled: bool,
}

#[derive(Debug)]
pub struct SetPreviewEnabled;

impl Operation<AppHandle> for SetPreviewEnabled {
    const NAME: &'static str = "set_preview_enabled";
    const DESCRIPTION: &'static str = "Turns the main window's preview on or off.";
    type Args = SetPreviewEnabledArgs;
    type Output = ();

    fn run(
        app: &AppHandle,
        args: SetPreviewEnabledArgs,
    ) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.enabled);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, enabled: bool) {
    let state = app.state::<PreviewHandle>();
    state.set_preview_enabled(enabled);
}

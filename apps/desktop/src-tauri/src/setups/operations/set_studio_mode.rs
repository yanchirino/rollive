use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetStudioModeArgs {
    pub enabled: bool,
}

#[derive(Debug)]
pub struct SetStudioMode;

impl Operation<AppHandle> for SetStudioMode {
    const NAME: &'static str = "set_studio_mode";
    const DESCRIPTION: &'static str =
        "Remembers studio mode so the app opens with it as it was left.";
    type Args = SetStudioModeArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SetStudioModeArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.enabled).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, enabled: bool) -> Result<()> {
    let state = app.state::<SetupState>();
    lock(&state).set_studio_mode(enabled)
}

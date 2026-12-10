use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{Hotkey, Setup};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetHotkeysArgs {
    pub hotkeys: Vec<Hotkey>,
}

#[derive(Debug)]
pub struct SetHotkeys;

impl Operation<AppHandle> for SetHotkeys {
    const NAME: &'static str = "set_hotkeys";
    const DESCRIPTION: &'static str = "Replaces the open setup's hotkeys.";
    type Args = SetHotkeysArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetHotkeysArgs) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.hotkeys).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, hotkeys: Vec<Hotkey>) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).configure(|setup| setup.hotkeys = hotkeys)
}

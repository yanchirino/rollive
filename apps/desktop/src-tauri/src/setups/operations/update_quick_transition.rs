use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{QuickTransition, Setup};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuickTransitionArgs {
    pub quick: QuickTransition,
}

#[derive(Debug)]
pub struct UpdateQuickTransition;

impl Operation<AppHandle> for UpdateQuickTransition {
    const NAME: &'static str = "update_quick_transition";
    const DESCRIPTION: &'static str =
        "Changes a quick transition's transition, duration or hotkey.";
    type Args = UpdateQuickTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: UpdateQuickTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.quick).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, quick: QuickTransition) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).try_configure(|setup| setup.transitions.update_quick(quick))
}

use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{QuickTransitionId, Setup};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RemoveQuickTransitionArgs {
    pub id: QuickTransitionId,
}

#[derive(Debug)]
pub struct RemoveQuickTransition;

impl Operation<AppHandle> for RemoveQuickTransition {
    const NAME: &'static str = "remove_quick_transition";
    const DESCRIPTION: &'static str = "Removes a quick transition.";
    type Args = RemoveQuickTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: RemoveQuickTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: QuickTransitionId) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).try_configure(|setup| setup.transitions.remove_quick(id))
}

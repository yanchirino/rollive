use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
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
pub struct RunQuickTransitionArgs {
    pub id: QuickTransitionId,
}

#[derive(Debug)]
pub struct RunQuickTransition;

impl Operation<AppHandle> for RunQuickTransition {
    const NAME: &'static str = "run_quick_transition";
    const DESCRIPTION: &'static str =
        "Runs a saved quick action, including when a keyboard shortcut targets it.";
    type Args = RunQuickTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: RunQuickTransitionArgs,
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
    let preview = app.state::<PreviewHandle>();
    lock(&state).quick_transition(id, preview.transition())
}

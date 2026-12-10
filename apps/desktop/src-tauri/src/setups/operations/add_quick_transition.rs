use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_scene::TransitionId;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AddQuickTransitionArgs {
    pub transition: TransitionId,
    pub duration_ms: u32,
}

#[derive(Debug)]
pub struct AddQuickTransition;

impl Operation<AppHandle> for AddQuickTransition {
    const NAME: &'static str = "add_quick_transition";
    const DESCRIPTION: &'static str = "Adds a quick transition button for studio mode.";
    type Args = AddQuickTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: AddQuickTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.transition, args.duration_ms).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, transition: TransitionId, duration_ms: u32) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).try_configure(|setup| {
        setup
            .transitions
            .add_quick(transition, duration_ms)
            .map(|_| ())
    })
}

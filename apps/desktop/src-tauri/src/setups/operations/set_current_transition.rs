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
pub struct SetCurrentTransitionArgs {
    pub id: TransitionId,
}

#[derive(Debug)]
pub struct SetCurrentTransition;

impl Operation<AppHandle> for SetCurrentTransition {
    const NAME: &'static str = "set_current_transition";
    const DESCRIPTION: &'static str = "Chooses the transition used when switching scenes.";
    type Args = SetCurrentTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetCurrentTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: TransitionId) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).try_configure(|setup| setup.transitions.set_current(id))
}

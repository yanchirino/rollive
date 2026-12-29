use super::super::error::{Result, ServiceError};
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
#[allow(unused_imports)]
use crate::setups::support::{SetupState, edit_transitions};
use rollive_scene::TransitionId;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RemoveTransitionArgs {
    pub id: TransitionId,
}

#[derive(Debug)]
pub struct RemoveTransition;

impl Operation<AppHandle> for RemoveTransition {
    const NAME: &'static str = "remove_transition";
    const DESCRIPTION: &'static str =
        "Removes a transition and retargets its quick actions and scene overrides.";
    type Args = RemoveTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: RemoveTransitionArgs,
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
    let preview = app.state::<PreviewHandle>();
    if preview.transition().transitioning() {
        return Err(ServiceError::TransitionRunning);
    }
    edit_transitions(&app, &state, &preview, |setup| setup.remove_transition(id))
}

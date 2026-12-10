use super::super::error::Result;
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
pub struct RenameTransitionArgs {
    pub id: TransitionId,
    pub name: String,
}

#[derive(Debug)]
pub struct RenameTransition;

impl Operation<AppHandle> for RenameTransition {
    const NAME: &'static str = "rename_transition";
    const DESCRIPTION: &'static str = "Renames a scene transition.";
    type Args = RenameTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: RenameTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.id, args.name).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: TransitionId, name: String) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let preview = app.state::<PreviewHandle>();
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.rename(id, &name)
    })
}

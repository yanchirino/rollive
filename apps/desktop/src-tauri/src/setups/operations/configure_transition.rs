use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
#[allow(unused_imports)]
use crate::setups::support::{SetupState, edit_transitions};
use rollive_scene::{TransitionId, TransitionKind};
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConfigureTransitionArgs {
    pub id: TransitionId,
    pub kind: TransitionKind,
}

#[derive(Debug)]
pub struct ConfigureTransition;

impl Operation<AppHandle> for ConfigureTransition {
    const NAME: &'static str = "configure_transition";
    const DESCRIPTION: &'static str = "Replaces a transition's settings; cut and fade have none.";
    type Args = ConfigureTransitionArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: ConfigureTransitionArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.id, args.kind).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: TransitionId, kind: TransitionKind) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let preview = app.state::<PreviewHandle>();
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.configure(id, kind)
    })
}

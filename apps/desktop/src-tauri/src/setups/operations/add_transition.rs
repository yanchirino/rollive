use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
#[allow(unused_imports)]
use crate::setups::support::{SetupState, edit_transitions};
use rollive_scene::TransitionKind;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AddTransitionArgs {
    pub name: String,
    pub kind: TransitionKind,
}

#[derive(Debug)]
pub struct AddTransition;

impl Operation<AppHandle> for AddTransition {
    const NAME: &'static str = "add_transition";
    const DESCRIPTION: &'static str = "Adds a scene transition.";
    type Args = AddTransitionArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: AddTransitionArgs) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.name, args.kind).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, name: String, kind: TransitionKind) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let preview = app.state::<PreviewHandle>();
    edit_transitions(&app, &state, &preview, |setup| {
        setup.transitions.add(&name, kind).map(|_| ())
    })
}

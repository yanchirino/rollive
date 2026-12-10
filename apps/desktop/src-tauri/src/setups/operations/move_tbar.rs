use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
use crate::preview::PreviewHandle;
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MoveTbarArgs {
    pub position: u32,
}

#[derive(Debug)]
pub struct MoveTbar;

impl Operation<AppHandle> for MoveTbar {
    const NAME: &'static str = "move_tbar";
    const DESCRIPTION: &'static str = "Moves the T-bar to `position` of 1024 steps.";
    type Args = MoveTbarArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: MoveTbarArgs) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.position).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, position: u32) -> Result<Setup> {
    let state = app.state::<SetupState>();
    let preview = app.state::<PreviewHandle>();
    lock(&state).move_tbar(position, preview.transition())
}

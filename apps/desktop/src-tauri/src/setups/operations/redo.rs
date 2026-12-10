use super::super::error::Result;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Setup;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct Redo;

impl Operation<AppHandle> for Redo {
    const NAME: &'static str = "redo";
    const DESCRIPTION: &'static str = "Redoes the last undone edit.";
    type Args = NoArgs;
    type Output = Setup;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Setup, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).redo()
}

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::SetupService;
use crate::setups::support::step_history;
use rollive_setup::Setup;
use tauri::AppHandle;

#[derive(Debug)]
pub struct Undo;

impl Operation<AppHandle> for Undo {
    const NAME: &'static str = "undo";
    const DESCRIPTION: &'static str = "Undoes the last edit to the open setup.";
    type Args = NoArgs;
    type Output = Setup;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Setup, OperationError> {
        step_history(app, SetupService::undo, SetupService::redo).map_err(OperationError::failed)
    }
}

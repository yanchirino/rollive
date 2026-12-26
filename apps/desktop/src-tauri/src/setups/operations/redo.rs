use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::SetupService;
use crate::setups::support::step_history;
use rollive_setup::Setup;
use tauri::AppHandle;

#[derive(Debug)]
pub struct Redo;

impl Operation<AppHandle> for Redo {
    const NAME: &'static str = "redo";
    const DESCRIPTION: &'static str = "Redoes the last undone edit.";
    type Args = NoArgs;
    type Output = Setup;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Setup, OperationError> {
        step_history(app, SetupService::redo, SetupService::undo).map_err(OperationError::failed)
    }
}

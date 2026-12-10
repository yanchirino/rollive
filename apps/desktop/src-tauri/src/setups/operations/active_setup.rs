use rollive_setup::Setup;
use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug)]
pub struct ActiveSetup;

impl Operation<AppHandle> for ActiveSetup {
    const NAME: &'static str = "active_setup";
    const DESCRIPTION: &'static str =
        "The open setup with its scenes, sources, outputs and settings; null when none is open.";
    type Args = NoArgs;
    type Output = Option<Setup>;

    fn run(app: &AppHandle, _: NoArgs) -> Result<Self::Output, OperationError> {
        Ok(lock(&app.state::<SetupState>()).active().cloned())
    }
}

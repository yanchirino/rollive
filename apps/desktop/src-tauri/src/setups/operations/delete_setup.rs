use tauri::{AppHandle, Manager};

use super::SetupName;
use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug)]
pub struct DeleteSetup;

impl Operation<AppHandle> for DeleteSetup {
    const NAME: &'static str = "delete_setup";
    const DESCRIPTION: &'static str = "Deletes a saved setup; the open one cannot be deleted.";
    type Args = SetupName;
    type Output = ();

    fn run(app: &AppHandle, args: SetupName) -> Result<(), OperationError> {
        Ok(lock(&app.state::<SetupState>()).delete(&args.name)?)
    }
}

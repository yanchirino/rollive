use rollive_setup::Setup;
use tauri::{AppHandle, Manager};

use super::SetupName;
use crate::catalog::{Operation, OperationError};
use crate::guests::GuestHub;
use crate::preview::PreviewHandle;
use crate::setups::support::{SetupState, refresh_stingers};
use crate::shared::lock;

#[derive(Debug)]
pub struct ActivateSetup;

impl Operation<AppHandle> for ActivateSetup {
    const NAME: &'static str = "activate_setup";
    const DESCRIPTION: &'static str = "Opens a saved setup in place of the current one.";
    type Args = SetupName;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetupName) -> Result<Setup, OperationError> {
        tracing::info!(setup = %args.name, "setup activated");
        let setup = lock(&app.state::<SetupState>()).activate(&args.name)?;
        app.state::<GuestHub>().set_studio(&setup.name);
        crate::projector::reopen(app);
        refresh_stingers(app, &app.state::<PreviewHandle>(), &setup);
        Ok(setup)
    }
}

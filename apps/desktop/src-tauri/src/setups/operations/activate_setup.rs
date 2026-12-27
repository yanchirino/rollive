use rollive_setup::Setup;
use tauri::{AppHandle, Manager};

use super::SetupName;
use crate::catalog::{Operation, OperationError};
use crate::guests::GuestHub;
use crate::preview::PreviewHandle;
use crate::setups::ServiceError;
use crate::setups::support::{SetupState, refresh_stingers};
use crate::shared::lock;
use crate::streaming::StreamingHandle;

#[derive(Debug)]
pub struct ActivateSetup;

impl Operation<AppHandle> for ActivateSetup {
    const NAME: &'static str = "activate_setup";
    const DESCRIPTION: &'static str = "Opens a saved setup in place of the current one.";
    type Args = SetupName;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetupName) -> Result<Setup, OperationError> {
        let setup = {
            let state = app.state::<SetupState>();
            let mut service = lock(&state);
            if app.state::<StreamingHandle>().streams_vertical()
                && !service.has_vertical(&args.name)?
            {
                return Err(ServiceError::VerticalStreaming.into());
            }
            service.activate(&args.name)?
        };
        tracing::info!(setup = %args.name, "setup activated");
        app.state::<GuestHub>().set_studio(&setup.name);
        crate::projector::reopen(app);
        refresh_stingers(app, &app.state::<PreviewHandle>(), &setup);
        Ok(setup)
    }
}

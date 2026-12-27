use super::super::StreamingHandle;
use crate::catalog::{Operation, OperationError};
use crate::setups::ServiceError;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetVerticalDestinationsArgs {
    pub destinations: Vec<Uuid>,
}

#[derive(Debug)]
pub struct SetVerticalDestinations;

impl Operation<AppHandle> for SetVerticalDestinations {
    const NAME: &'static str = "set_vertical_destinations";
    const DESCRIPTION: &'static str = "Saves which destinations get the vertical canvas instead of the main one; refused while live.";
    type Args = SetVerticalDestinationsArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetVerticalDestinationsArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app, args.destinations).map_err(OperationError::failed)
    }
}

fn perform(app: &AppHandle, destinations: Vec<Uuid>) -> Result<Setup, ServiceError> {
    let setups = app.state::<SetupState>();
    let mut service = lock(&setups);
    if app.state::<StreamingHandle>().is_active() {
        return Err(ServiceError::FormatWhileLive);
    }
    service.set_vertical_destinations(destinations)
}

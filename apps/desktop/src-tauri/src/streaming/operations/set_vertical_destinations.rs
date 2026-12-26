use super::super::support::sync_live;
use crate::catalog::{Operation, OperationError};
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
    const DESCRIPTION: &'static str = "Saves which destinations get the vertical canvas instead of the main one and, while live, moves their links.";
    type Args = SetVerticalDestinationsArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetVerticalDestinationsArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app, args.destinations).map_err(OperationError::failed)
    }
}

fn perform(app: &AppHandle, destinations: Vec<Uuid>) -> Result<Setup, String> {
    let setups = app.state::<SetupState>();
    let mut service = lock(&setups);
    let setup = service
        .set_vertical_destinations(destinations)
        .map_err(|e| e.to_string())?;
    sync_live(app, &setup, &service.streamed())?;
    Ok(setup)
}

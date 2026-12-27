use super::super::StreamingHandle;
use super::super::support::sync_live;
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
pub struct SetStreamedDestinationsArgs {
    pub destinations: Vec<Uuid>,
}

#[derive(Debug)]
pub struct SetStreamedDestinations;

impl Operation<AppHandle> for SetStreamedDestinations {
    const NAME: &'static str = "set_streamed_destinations";
    const DESCRIPTION: &'static str = "Saves which destinations the active setup streams to and, while live, opens or closes their links without touching the others.";
    type Args = SetStreamedDestinationsArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetStreamedDestinationsArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.destinations).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, destinations: Vec<Uuid>) -> Result<Setup, String> {
    let setups = app.state::<SetupState>();
    let mut service = lock(&setups);
    let has_vertical = service
        .active()
        .is_some_and(|setup| setup.scenes.vertical.is_some());
    if !has_vertical && app.state::<StreamingHandle>().holds_vertical(&destinations) {
        return Err(ServiceError::VerticalStreaming.to_string());
    }
    let setup = service
        .set_destinations(destinations)
        .map_err(|e| e.to_string())?;
    sync_live(&app, &setup, &service.streamed())?;
    Ok(setup)
}

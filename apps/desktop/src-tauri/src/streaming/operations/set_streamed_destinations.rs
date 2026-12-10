use super::super::handle::StreamingHandle;
use super::super::targets::stream_targets;
use crate::catalog::{Operation, OperationError};
use crate::keychain::Keychain;
use crate::setups::support::SetupState;
use crate::shared::lock;
#[allow(unused_imports)]
use crate::streaming::support::*;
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
    let streaming = app.state::<StreamingHandle>();
    let mut service = lock(&setups);
    let setup = service
        .set_destinations(destinations)
        .map_err(|e| e.to_string())?;
    streaming.sync(stream_targets(&setup, &service.streamed(), |id| {
        Keychain.key(id)
    }));
    Ok(setup)
}

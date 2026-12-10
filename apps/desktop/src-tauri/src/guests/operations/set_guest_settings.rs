use super::super::hub::GuestHub;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use crate::setups::ServiceError;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_guest::GuestSettings;
use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetGuestSettingsArgs {
    pub settings: GuestSettings,
}

#[derive(Debug)]
pub struct SetGuestSettings;

impl Operation<AppHandle> for SetGuestSettings {
    const NAME: &'static str = "set_guest_settings";
    const DESCRIPTION: &'static str =
        "Saves the active setup's guest settings and applies them to the open room.";
    type Args = SetGuestSettingsArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetGuestSettingsArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.settings).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, settings: GuestSettings) -> Result<Setup, ServiceError> {
    let state = app.state::<SetupState>();
    let hub = app.state::<GuestHub>();
    let setup = lock(&state).configure(|setup| setup.guests = settings)?;
    hub.set_settings(settings);
    Ok(setup)
}

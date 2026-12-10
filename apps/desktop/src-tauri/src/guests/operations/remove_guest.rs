use super::super::hub::GuestHub;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use rollive_guest::RoomError;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RemoveGuestArgs {
    pub id: Uuid,
}

#[derive(Debug)]
pub struct RemoveGuest;

impl Operation<AppHandle> for RemoveGuest {
    const NAME: &'static str = "remove_guest";
    const DESCRIPTION: &'static str = "Removes a guest from the call.";
    type Args = RemoveGuestArgs;
    type Output = ();

    fn run(app: &AppHandle, args: RemoveGuestArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: Uuid) -> Result<(), RoomError> {
    let hub = app.state::<GuestHub>();
    hub.remove(id)
}

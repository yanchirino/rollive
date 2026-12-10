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
pub struct AdmitGuestArgs {
    pub id: Uuid,
}

#[derive(Debug)]
pub struct AdmitGuest;

impl Operation<AppHandle> for AdmitGuest {
    const NAME: &'static str = "admit_guest";
    const DESCRIPTION: &'static str = "Lets a waiting guest into a slot of the call.";
    type Args = AdmitGuestArgs;
    type Output = ();

    fn run(app: &AppHandle, args: AdmitGuestArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: Uuid) -> Result<(), RoomError> {
    let hub = app.state::<GuestHub>();
    tracing::info!(%id, "guest admitted");
    hub.admit(id)
}

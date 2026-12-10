use super::super::hub::GuestHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct CloseGuests;

impl Operation<AppHandle> for CloseGuests {
    const NAME: &'static str = "close_guests";
    const DESCRIPTION: &'static str = "Closes the guest room and disconnects every guest.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone());
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) {
    let hub = app.state::<GuestHub>();
    hub.close();
}

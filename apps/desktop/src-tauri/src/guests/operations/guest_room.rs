use super::super::hub::GuestHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use rollive_guest::Room;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GuestRoom;

impl Operation<AppHandle> for GuestRoom {
    const NAME: &'static str = "guest_room";
    const DESCRIPTION: &'static str =
        "The guest room: link, guests waiting and guests in each slot.";
    type Args = NoArgs;
    type Output = Room;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Room, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Room {
    let hub = app.state::<GuestHub>();
    hub.room()
}

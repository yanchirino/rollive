use super::super::pending_update::PendingUpdate;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::updates::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct CancelUpdate;

impl Operation<AppHandle> for CancelUpdate {
    const NAME: &'static str = "cancel_update";
    const DESCRIPTION: &'static str = "Cancels the update being downloaded.";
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
    let pending = app.state::<PendingUpdate>();
    pending.cancel();
}

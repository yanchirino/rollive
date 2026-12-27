use super::super::pending_update::PendingUpdate;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::updates::support::{NOTHING_TO_INSTALL, ON_AIR, on_air};
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct InstallUpdate;

impl Operation<AppHandle> for InstallUpdate {
    const NAME: &'static str = "install_update";
    const DESCRIPTION: &'static str =
        "Installs the downloaded update and restarts; refused while streaming or recording.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<(), String> {
    if on_air(&app) {
        return Err(ON_AIR.into());
    }
    let pending = app.state::<PendingUpdate>();
    let update = pending.get().ok_or(NOTHING_TO_INSTALL)?;
    let package = pending.take_package().ok_or(NOTHING_TO_INSTALL)?;
    if let Err(error) = update.install(&package) {
        tracing::error!(%error, "update install failed");
        pending.store(package);
        return Err(error.to_string());
    }
    tracing::info!("update installed, restarting");
    app.restart()
}

use super::super::pending_update::PendingUpdate;
use super::super::update_info::UpdateInfo;
use super::super::update_status::UpdateStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::updates::support::configured;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::UpdaterExt;

const MS_PER_SECOND: i64 = 1000;

#[derive(Debug)]
pub struct CheckForUpdate;

impl Operation<AppHandle> for CheckForUpdate {
    const NAME: &'static str = "check_for_update";
    const DESCRIPTION: &'static str =
        "Looks for a newer stable release and remembers it for `install_update`.";
    type Args = NoArgs;
    type Output = UpdateStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<UpdateStatus, OperationError> {
        tauri::async_runtime::block_on(perform(app.clone())).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle) -> Result<UpdateStatus, String> {
    let pending = app.state::<PendingUpdate>();
    if !configured(&app) {
        return Ok(UpdateStatus::Disabled);
    }
    let found = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(error) => Err(error),
    };
    match found {
        Ok(Some(update)) => {
            let info = UpdateInfo {
                version: update.version.clone(),
                current_version: update.current_version.clone(),
                notes: update.body.clone().unwrap_or_default(),
                published_at: update
                    .date
                    .map(|date| date.unix_timestamp() * MS_PER_SECOND),
            };
            pending.set(Some(update));
            Ok(UpdateStatus::Available(info))
        }
        Ok(None) => {
            pending.set(None);
            Ok(UpdateStatus::UpToDate)
        }
        Err(error) => {
            tracing::warn!(%error, "update check failed");
            Ok(UpdateStatus::Failed)
        }
    }
}

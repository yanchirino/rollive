use super::super::pending_update::PendingUpdate;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::updates::support::NOTHING_TO_INSTALL;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct DownloadUpdate;

impl Operation<AppHandle> for DownloadUpdate {
    const NAME: &'static str = "download_update";
    const DESCRIPTION: &'static str = "Downloads and verifies the update the last check found, keeping it ready to install; answers its size in bytes.";
    type Args = NoArgs;
    type Output = f64;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<f64, OperationError> {
        tauri::async_runtime::block_on(perform(app.clone())).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle) -> Result<f64, String> {
    let pending = app.state::<PendingUpdate>();
    if let Some(size) = pending.package_size() {
        return Ok(size);
    }
    let update = pending.get().ok_or(NOTHING_TO_INSTALL)?;
    let package = update.download(|_, _| {}, || {}).await.map_err(|error| {
        tracing::warn!(%error, "update download failed");
        error.to_string()
    })?;
    pending.store(package);
    pending
        .package_size()
        .ok_or_else(|| NOTHING_TO_INSTALL.into())
}

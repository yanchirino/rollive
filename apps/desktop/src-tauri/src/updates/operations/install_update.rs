use super::super::pending_update::PendingUpdate;
use super::super::progress_throttle::ProgressThrottle;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::shared::AppEvent;
#[allow(unused_imports)]
use crate::updates::support::{CANCELLED, NOTHING_TO_INSTALL};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug)]
pub struct InstallUpdate;

impl Operation<AppHandle> for InstallUpdate {
    const NAME: &'static str = "install_update";
    const DESCRIPTION: &'static str = "Downloads and installs the update the last check found, reporting progress, then restarts.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        tauri::async_runtime::block_on(perform(app.clone())).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform(app: AppHandle) -> Result<(), String> {
    let pending = app.state::<PendingUpdate>();
    let update = pending.get().ok_or(NOTHING_TO_INSTALL)?;
    let (done, finished) = tokio::sync::oneshot::channel();
    let events = app.clone();
    let download = tauri::async_runtime::spawn(async move {
        let mut throttle = ProgressThrottle::default();
        let installed = update
            .download_and_install(
                |bytes, total| {
                    if let Some(progress) = throttle.chunk(bytes, total, Instant::now()) {
                        let _ = events.emit(AppEvent::UpdateProgress.name(), progress);
                    }
                },
                || {},
            )
            .await;
        let _ = done.send(installed);
    });
    pending.start(download);
    match finished.await {
        Ok(Ok(())) => {
            tracing::info!("update installed, restarting");
            app.restart()
        }
        Ok(Err(error)) => {
            tracing::error!(%error, "update install failed");
            Err(error.to_string())
        }
        Err(_) => Err(CANCELLED.into()),
    }
}

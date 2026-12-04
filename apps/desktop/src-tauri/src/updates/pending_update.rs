use crate::shared::lock;
use std::sync::Mutex;

use tauri::async_runtime::JoinHandle;
use tauri_plugin_updater::Update;

/// The update the last check found and the download in flight, so it can be installed or
/// cancelled without checking again.
#[derive(Default)]
pub struct PendingUpdate {
    update: Mutex<Option<Update>>,
    download: Mutex<Option<JoinHandle<()>>>,
}

#[allow(
    clippy::missing_fields_in_debug,
    reason = "the update carries its download URL and signature"
)]
impl std::fmt::Debug for PendingUpdate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PendingUpdate").finish_non_exhaustive()
    }
}

impl PendingUpdate {
    pub fn set(&self, update: Option<Update>) {
        *lock(&self.update) = update;
    }

    pub fn get(&self) -> Option<Update> {
        lock(&self.update).clone()
    }

    pub fn start(&self, download: JoinHandle<()>) {
        *lock(&self.download) = Some(download);
    }

    pub fn cancel(&self) {
        if let Some(download) = lock(&self.download).take() {
            download.abort();
        }
    }
}

use crate::shared::lock;
use std::sync::Mutex;

use tauri_plugin_updater::Update;

/// The update the last check found and, once downloaded, its verified package, so applying it
/// needs no network.
#[derive(Default)]
pub struct PendingUpdate {
    update: Mutex<Option<Update>>,
    package: Mutex<Option<Vec<u8>>>,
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
    /// Keeps the downloaded package while the version stays the same, so the hourly check does
    /// not download it again.
    pub fn set(&self, update: Option<Update>) {
        let mut current = lock(&self.update);
        let version = |u: &Option<Update>| u.as_ref().map(|u| u.version.clone());
        if version(&current) != version(&update) {
            *lock(&self.package) = None;
        }
        *current = update;
    }

    pub fn get(&self) -> Option<Update> {
        lock(&self.update).clone()
    }

    pub fn store(&self, package: Vec<u8>) {
        *lock(&self.package) = Some(package);
    }

    /// Bytes of the downloaded package, once there is one.
    #[allow(clippy::cast_precision_loss, reason = "far below 2^53 bytes")]
    pub fn package_size(&self) -> Option<f64> {
        lock(&self.package).as_ref().map(|p| p.len() as f64)
    }

    pub fn take_package(&self) -> Option<Vec<u8>> {
        lock(&self.package).take()
    }
}

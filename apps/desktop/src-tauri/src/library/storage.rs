use std::path::Path;

use serde::Serialize;
use sysinfo::Disks;

/// Free and total bytes of the disk holding the recordings folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub free_bytes: u64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub total_bytes: u64,
}

/// Picks the disk whose mount point is the longest prefix of `folder`.
pub fn storage_for(folder: &Path, disks: &[(&Path, u64, u64)]) -> StorageInfo {
    disks
        .iter()
        .filter(|(mount, _, _)| folder.starts_with(mount))
        .max_by_key(|(mount, _, _)| mount.as_os_str().len())
        .map_or_else(StorageInfo::default, |(_, free, total)| StorageInfo {
            free_bytes: *free,
            total_bytes: *total,
        })
}

/// Free and total bytes of the disk holding `folder`, read from the system now.
pub fn folder_storage(folder: &Path) -> Result<StorageInfo, sysinfo::Error> {
    let disks = Disks::new_with_refreshed_list()?;
    let list: Vec<(&Path, u64, u64)> = disks
        .iter()
        .map(|d| (d.mount_point(), d.available_space(), d.total_space()))
        .collect();
    Ok(storage_for(folder, &list))
}

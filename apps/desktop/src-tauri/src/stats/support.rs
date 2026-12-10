use std::sync::Mutex;

use super::disk_free_cache::DiskFreeCache;
use super::probe::StatsProbe;

pub type StatsState = Mutex<StatsProbe>;
pub type DiskFreeState = Mutex<DiskFreeCache>;

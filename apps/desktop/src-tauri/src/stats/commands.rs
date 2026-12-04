#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use super::disk_free_cache::DiskFreeCache;
use super::probe::StatsProbe;
use super::stats_sources::StatsSources;
use super::system_stats::SystemStats;
use crate::shared::lock;

pub type StatsState = Mutex<StatsProbe>;
pub type DiskFreeState = Mutex<DiskFreeCache>;

#[tauri::command(async)]
pub fn system_stats(app: AppHandle, state: State<'_, StatsState>) -> SystemStats {
    let machine = lock(&state).sample();
    let movies = app.path().video_dir().ok();
    StatsSources::of(&app).collect(machine, movies.as_deref())
}

use super::super::stats_sources::StatsSources;
use super::super::system_stats::SystemStats;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::shared::lock;
#[allow(unused_imports)]
use crate::stats::support::StatsState;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetSystemStats;

impl Operation<AppHandle> for GetSystemStats {
    const NAME: &'static str = "system_stats";
    const DESCRIPTION: &'static str = "CPU, memory, disk, frame rate and dropped frames right now.";
    type Args = NoArgs;
    type Output = SystemStats;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<SystemStats, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> SystemStats {
    let state = app.state::<StatsState>();
    let machine = lock(&state).sample();
    let movies = app.path().video_dir().ok();
    StatsSources::of(&app).collect(machine, movies.as_deref())
}

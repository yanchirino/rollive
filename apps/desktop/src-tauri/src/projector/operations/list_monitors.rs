use super::super::windows;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::projector::commands::*;
use rollive_setup::MonitorId;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListMonitors;

impl Operation<AppHandle> for ListMonitors {
    const NAME: &'static str = "list_monitors";
    const DESCRIPTION: &'static str = "Lists the displays a projector can open on.";
    type Args = NoArgs;
    type Output = Vec<MonitorId>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<MonitorId>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<MonitorId> {
    windows::monitors(&app)
}

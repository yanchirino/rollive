use super::super::update_overview::UpdateOverview;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::updates::support::configured;
use tauri::AppHandle;

#[derive(Debug)]
pub struct GetUpdateOverview;

impl Operation<AppHandle> for GetUpdateOverview {
    const NAME: &'static str = "update_overview";
    const DESCRIPTION: &'static str =
        "The installed version and whether automatic updates are set up.";
    type Args = NoArgs;
    type Output = UpdateOverview;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<UpdateOverview, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> UpdateOverview {
    UpdateOverview {
        current_version: app.package_info().version.to_string(),
        configured: configured(&app),
    }
}

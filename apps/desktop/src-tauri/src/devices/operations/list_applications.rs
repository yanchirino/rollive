use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::ApplicationInfo;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListApplications;

impl Operation<AppHandle> for ListApplications {
    const NAME: &'static str = "list_applications";
    const DESCRIPTION: &'static str = "Lists the running applications that can be captured.";
    type Args = NoArgs;
    type Output = Vec<ApplicationInfo>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<ApplicationInfo>, OperationError> {
        perform().map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Result<Vec<ApplicationInfo>, String> {
    rollive_capture::applications().map_err(|e| e.to_string())
}

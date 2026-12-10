use super::super::log_handle::LogHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug)]
pub struct OpenLogs;

impl Operation<AppHandle> for OpenLogs {
    const NAME: &'static str = "open_logs";
    const DESCRIPTION: &'static str = "Opens the logs folder in the file manager.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<(), String> {
    let logs = app.state::<LogHandle>();
    app.opener()
        .open_path(logs.dir().to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

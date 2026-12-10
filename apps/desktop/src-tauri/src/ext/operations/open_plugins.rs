use super::super::hub::ExtHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug)]
pub struct OpenPlugins;

impl Operation<AppHandle> for OpenPlugins {
    const NAME: &'static str = "open_plugins";
    const DESCRIPTION: &'static str = "Opens the plugins folder in the file manager.";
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
    let hub = app.state::<ExtHub>();
    app.opener()
        .open_path(hub.dir().to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

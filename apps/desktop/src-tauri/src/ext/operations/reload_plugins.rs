use super::super::hub::ExtHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::remote::run_action;
use rollive_remote::Handler;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ReloadPlugins;

impl Operation<AppHandle> for ReloadPlugins {
    const NAME: &'static str = "reload_plugins";
    const DESCRIPTION: &'static str =
        "Loads the plugins folder again, picking up added or removed scripts.";
    type Args = NoArgs;
    type Output = Vec<String>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<String>, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<Vec<String>, String> {
    let hub = app.state::<ExtHub>();
    let actions = app.clone();
    let requester: Handler = Arc::new(move |action| run_action(&actions, action));
    hub.reload(&requester).map_err(|e| e.to_string())
}

use super::super::hub::ExtHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct Plugins;

impl Operation<AppHandle> for Plugins {
    const NAME: &'static str = "plugins";
    const DESCRIPTION: &'static str = "Lists the installed script plugins.";
    type Args = NoArgs;
    type Output = Vec<String>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<String>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<String> {
    let hub = app.state::<ExtHub>();
    hub.names()
}

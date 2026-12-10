use super::super::browser_hub::BrowserHub;
#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use tauri::AppHandle;

#[derive(Debug)]
pub struct BrowserAvailable;

impl Operation<AppHandle> for BrowserAvailable {
    const NAME: &'static str = "browser_available";
    const DESCRIPTION: &'static str = "Whether web page sources can render on this installation.";
    type Args = NoArgs;
    type Output = bool;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<bool, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> bool {
    BrowserHub::available()
}

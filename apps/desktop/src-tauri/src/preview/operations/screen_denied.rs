use super::super::preview_handle::PreviewHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ScreenDenied;

impl Operation<AppHandle> for ScreenDenied {
    const NAME: &'static str = "screen_denied";
    const DESCRIPTION: &'static str =
        "Whether the system refuses to let Rollive record the screen.";
    type Args = NoArgs;
    type Output = bool;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<bool, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> bool {
    let preview = app.state::<PreviewHandle>();
    preview.screen_denied()
}

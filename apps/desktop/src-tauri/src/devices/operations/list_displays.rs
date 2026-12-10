use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::DisplayInfo;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListDisplays;

impl Operation<AppHandle> for ListDisplays {
    const NAME: &'static str = "list_displays";
    const DESCRIPTION: &'static str = "Lists the displays that can be captured.";
    type Args = NoArgs;
    type Output = Vec<DisplayInfo>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<DisplayInfo>, OperationError> {
        perform().map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Result<Vec<DisplayInfo>, String> {
    rollive_capture::displays().map_err(|e| e.to_string())
}

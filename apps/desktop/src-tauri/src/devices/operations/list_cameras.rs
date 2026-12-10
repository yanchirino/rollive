use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::CameraInfo;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListCameras;

impl Operation<AppHandle> for ListCameras {
    const NAME: &'static str = "list_cameras";
    const DESCRIPTION: &'static str = "Lists the connected cameras.";
    type Args = NoArgs;
    type Output = Vec<CameraInfo>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<CameraInfo>, OperationError> {
        perform().map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Result<Vec<CameraInfo>, String> {
    rollive_capture::cameras().map_err(|e| e.to_string())
}

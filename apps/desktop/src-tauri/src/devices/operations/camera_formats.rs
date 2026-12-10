use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::CameraFormats;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GetCameraFormatsArgs {
    pub device_id: String,
}

#[derive(Debug)]
pub struct GetCameraFormats;

impl Operation<AppHandle> for GetCameraFormats {
    const NAME: &'static str = "camera_formats";
    const DESCRIPTION: &'static str = "The resolutions and frame rates a camera supports.";
    type Args = GetCameraFormatsArgs;
    type Output = CameraFormats;

    fn run(
        _: &AppHandle,
        args: GetCameraFormatsArgs,
    ) -> std::result::Result<CameraFormats, OperationError> {
        perform(args.device_id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(device_id: String) -> Result<CameraFormats, String> {
    rollive_capture::camera_formats(&device_id).map_err(|e| e.to_string())
}

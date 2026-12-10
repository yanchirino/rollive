use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::virtual_camera::support::EXTENSION_SETTINGS;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

#[derive(Debug)]
pub struct OpenCameraExtensionSettings;

impl Operation<AppHandle> for OpenCameraExtensionSettings {
    const NAME: &'static str = "open_camera_extension_settings";
    const DESCRIPTION: &'static str =
        "Opens the system settings where the virtual camera extension is allowed.";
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
    app.opener()
        .open_url(EXTENSION_SETTINGS, None::<&str>)
        .map_err(|e| e.to_string())
}

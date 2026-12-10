use super::super::facts::facts;
use super::super::handle::VirtualCameraHandle;
use super::super::virtual_camera_state::VirtualCameraState;
use super::super::virtual_camera_status::VirtualCameraStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
#[allow(unused_imports)]
use crate::virtual_camera::support::output;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StartVirtualCamera;

impl Operation<AppHandle> for StartVirtualCamera {
    const NAME: &'static str = "start_virtual_camera";
    const DESCRIPTION: &'static str = "Turns the camera on once the extension is ready; otherwise the status says what is missing.";
    type Args = NoArgs;
    type Output = VirtualCameraStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<VirtualCameraStatus, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> VirtualCameraStatus {
    let camera = app.state::<VirtualCameraHandle>();
    let setups = app.state::<SetupState>();
    let ready =
        VirtualCameraStatus::of(facts(false), output(&setups)).state == VirtualCameraState::Ready;
    camera.set_on(ready);
    VirtualCameraStatus::of(facts(camera.is_on()), output(&setups))
}

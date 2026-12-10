use super::super::facts::facts;
use super::super::handle::VirtualCameraHandle;
use super::super::virtual_camera_status::VirtualCameraStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
#[allow(unused_imports)]
use crate::virtual_camera::support::output;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetVirtualCameraStatus;

impl Operation<AppHandle> for GetVirtualCameraStatus {
    const NAME: &'static str = "virtual_camera_status";
    const DESCRIPTION: &'static str = "Whether the virtual camera is on and what it shows.";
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
    VirtualCameraStatus::of(facts(camera.is_on()), output(&setups))
}

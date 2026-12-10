use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;
#[allow(unused_imports)]
use crate::virtual_camera::support::*;
use rollive_setup::{Setup, VirtualCameraOutput};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetVirtualCameraOutputArgs {
    pub output: VirtualCameraOutput,
}

#[derive(Debug)]
pub struct SetVirtualCameraOutput;

impl Operation<AppHandle> for SetVirtualCameraOutput {
    const NAME: &'static str = "set_virtual_camera_output";
    const DESCRIPTION: &'static str =
        "Chooses what the virtual camera shows: program, preview, a scene or a source.";
    type Args = SetVirtualCameraOutputArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetVirtualCameraOutputArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.output).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(
    app: AppHandle,
    output: VirtualCameraOutput,
) -> Result<Setup, crate::setups::ServiceError> {
    let setups = app.state::<SetupState>();
    lock(&setups).configure(|setup| setup.virtual_camera = output)
}

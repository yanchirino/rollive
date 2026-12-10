use crate::catalog::{NoArgs, Operation, OperationError};
use rollive_setup::EncoderId;
use tauri::AppHandle;

#[derive(Debug)]
pub struct VideoEncoders;

impl Operation<AppHandle> for VideoEncoders {
    const NAME: &'static str = "video_encoders";
    const DESCRIPTION: &'static str = "Video encoders that open on this machine, probed once.";
    type Args = NoArgs;
    type Output = Vec<EncoderId>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<EncoderId>, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Vec<EncoderId> {
    crate::encoding::video_encoders()
}

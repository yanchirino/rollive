use crate::catalog::{NoArgs, Operation, OperationError};
use rollive_setup::{COMMON_FRAME_RATES, FrameRate};
use tauri::AppHandle;

#[derive(Debug)]
pub struct CommonFrameRates;

impl Operation<AppHandle> for CommonFrameRates {
    const NAME: &'static str = "common_frame_rates";
    const DESCRIPTION: &'static str = "The frame rates the menu lists first.";
    type Args = NoArgs;
    type Output = Vec<FrameRate>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<FrameRate>, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Vec<FrameRate> {
    COMMON_FRAME_RATES.to_vec()
}

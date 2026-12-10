#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use tauri::AppHandle;

#[derive(Debug)]
pub struct NvidiaAudioAvailable;

impl Operation<AppHandle> for NvidiaAudioAvailable {
    const NAME: &'static str = "nvidia_audio_available";
    const DESCRIPTION: &'static str = "Whether NVIDIA audio effects can be used on this machine.";
    type Args = NoArgs;
    type Output = bool;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<bool, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> bool {
    rollive_audio::nvidia_audio_available()
}

use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::AudioDeviceInfo;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListAudioOutputs;

impl Operation<AppHandle> for ListAudioOutputs {
    const NAME: &'static str = "list_audio_outputs";
    const DESCRIPTION: &'static str = "Lists the speakers and other audio outputs.";
    type Args = NoArgs;
    type Output = Vec<AudioDeviceInfo>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<AudioDeviceInfo>, OperationError> {
        perform().map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Result<Vec<AudioDeviceInfo>, String> {
    rollive_capture::audio_outputs().map_err(|e| e.to_string())
}

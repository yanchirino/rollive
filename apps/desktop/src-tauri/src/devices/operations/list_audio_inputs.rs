use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::AudioDeviceInfo;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListAudioInputs;

impl Operation<AppHandle> for ListAudioInputs {
    const NAME: &'static str = "list_audio_inputs";
    const DESCRIPTION: &'static str = "Lists the microphones and other audio inputs.";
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
    rollive_capture::audio_inputs().map_err(|e| e.to_string())
}

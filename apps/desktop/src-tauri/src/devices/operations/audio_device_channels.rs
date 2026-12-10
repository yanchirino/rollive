use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceChannelsArgs {
    pub device_id: String,
    pub output: bool,
}

#[derive(Debug)]
pub struct AudioDeviceChannels;

impl Operation<AppHandle> for AudioDeviceChannels {
    const NAME: &'static str = "audio_device_channels";
    const DESCRIPTION: &'static str =
        "Channel count of an audio device, recording (`output == false`) or playing.";
    type Args = AudioDeviceChannelsArgs;
    type Output = u16;

    fn run(
        _: &AppHandle,
        args: AudioDeviceChannelsArgs,
    ) -> std::result::Result<u16, OperationError> {
        perform(args.device_id, args.output).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(device_id: String, output: bool) -> Result<u16, String> {
    let direction = if output {
        rollive_capture::AudioDirection::Output
    } else {
        rollive_capture::AudioDirection::Input
    };
    rollive_capture::device_channels(direction, &device_id).map_err(|e| e.to_string())
}

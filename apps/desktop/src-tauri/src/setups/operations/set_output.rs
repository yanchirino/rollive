use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{AudioOptions, RecordingSettings, Setup, StreamSettings, VideoSettings};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetOutputArgs {
    pub video: VideoSettings,
    pub recording: RecordingSettings,
    pub stream: StreamSettings,
    pub audio: AudioOptions,
}

#[derive(Debug)]
pub struct SetOutput;

impl Operation<AppHandle> for SetOutput {
    const NAME: &'static str = "set_output";
    const DESCRIPTION: &'static str =
        "Canvas, recording, streaming and audio options, saved together from the Settings window.";
    type Args = SetOutputArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetOutputArgs) -> std::result::Result<Setup, OperationError> {
        perform(
            app.clone(),
            args.video,
            args.recording,
            args.stream,
            args.audio,
        )
        .map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(
    app: AppHandle,
    video: VideoSettings,
    recording: RecordingSettings,
    stream: StreamSettings,
    audio: AudioOptions,
) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).configure(|setup| {
        setup.video = video;
        setup.recording = recording;
        setup.stream = stream;
        setup.audio.options = audio;
    })
}

use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_scene::SourceId;
use rollive_setup::{Setup, SourceAudio};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetSourceAudioArgs {
    pub source: SourceId,
    pub audio: SourceAudio,
}

#[derive(Debug)]
pub struct SetSourceAudio;

impl Operation<AppHandle> for SetSourceAudio {
    const NAME: &'static str = "set_source_audio";
    const DESCRIPTION: &'static str =
        "Sets a source's volume, mute, monitoring, balance, sync offset and tracks.";
    type Args = SetSourceAudioArgs;
    type Output = Setup;

    fn run(
        app: &AppHandle,
        args: SetSourceAudioArgs,
    ) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.source, args.audio).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId, audio: SourceAudio) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).set_source_audio(source, audio)
}

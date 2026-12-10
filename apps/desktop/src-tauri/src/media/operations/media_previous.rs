use super::super::media_hub::MediaHub;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use rollive_scene::{MediaCommand, SourceId};
use schemars::JsonSchema;
use serde::Deserialize;
use std::time::Instant;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MediaPreviousArgs {
    pub source: SourceId,
}

#[derive(Debug)]
pub struct MediaPrevious;

impl Operation<AppHandle> for MediaPrevious {
    const NAME: &'static str = "media_previous";
    const DESCRIPTION: &'static str = "Plays the previous file of a media playlist.";
    type Args = MediaPreviousArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaPreviousArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId) {
    let media = app.state::<MediaHub>();
    media.command(source, MediaCommand::Previous, Instant::now());
}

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
pub struct MediaPlayPauseArgs {
    pub source: SourceId,
    pub pause: bool,
}

#[derive(Debug)]
pub struct MediaPlayPause;

impl Operation<AppHandle> for MediaPlayPause {
    const NAME: &'static str = "media_play_pause";
    const DESCRIPTION: &'static str = "Plays or pauses a media source.";
    type Args = MediaPlayPauseArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaPlayPauseArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source, args.pause);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId, pause: bool) {
    let media = app.state::<MediaHub>();
    let command = if pause {
        MediaCommand::Pause
    } else {
        MediaCommand::Play
    };
    media.command(source, command, Instant::now());
}

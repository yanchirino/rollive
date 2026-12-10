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
pub struct MediaRestartArgs {
    pub source: SourceId,
}

#[derive(Debug)]
pub struct MediaRestart;

impl Operation<AppHandle> for MediaRestart {
    const NAME: &'static str = "media_restart";
    const DESCRIPTION: &'static str = "Plays a media source from the beginning.";
    type Args = MediaRestartArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaRestartArgs) -> std::result::Result<(), OperationError> {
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
    media.command(source, MediaCommand::Restart, Instant::now());
}

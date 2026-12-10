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
pub struct MediaSeekArgs {
    pub source: SourceId,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ms: u64,
}

#[derive(Debug)]
pub struct MediaSeek;

impl Operation<AppHandle> for MediaSeek {
    const NAME: &'static str = "media_seek";
    const DESCRIPTION: &'static str = "Moves a media source to a point in milliseconds.";
    type Args = MediaSeekArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaSeekArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source, args.ms);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId, ms: u64) {
    let media = app.state::<MediaHub>();
    media.command(source, MediaCommand::Seek { ms }, Instant::now());
}

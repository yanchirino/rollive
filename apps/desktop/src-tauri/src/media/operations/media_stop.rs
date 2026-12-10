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
pub struct MediaStopArgs {
    pub source: SourceId,
}

#[derive(Debug)]
pub struct MediaStop;

impl Operation<AppHandle> for MediaStop {
    const NAME: &'static str = "media_stop";
    const DESCRIPTION: &'static str = "Stops a media source.";
    type Args = MediaStopArgs;
    type Output = ();

    fn run(app: &AppHandle, args: MediaStopArgs) -> std::result::Result<(), OperationError> {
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
    media.command(source, MediaCommand::Stop, Instant::now());
}

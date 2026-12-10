use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{Setup, TRACK_COUNT};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetTrackNamesArgs {
    pub names: [String; TRACK_COUNT],
}

#[derive(Debug)]
pub struct SetTrackNames;

impl Operation<AppHandle> for SetTrackNames {
    const NAME: &'static str = "set_track_names";
    const DESCRIPTION: &'static str = "Names the audio tracks of recordings.";
    type Args = SetTrackNamesArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetTrackNamesArgs) -> std::result::Result<Setup, OperationError> {
        perform(app.clone(), args.names).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, names: [String; TRACK_COUNT]) -> Result<Setup> {
    let state = app.state::<SetupState>();
    lock(&state).set_track_names(names)
}

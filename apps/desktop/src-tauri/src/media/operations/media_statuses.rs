use super::super::media_hub::MediaHub;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_scene::MediaStatus;
use std::time::Instant;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct MediaStatuses;

impl Operation<AppHandle> for MediaStatuses {
    const NAME: &'static str = "media_statuses";
    const DESCRIPTION: &'static str =
        "Where each media source is: playing, paused or stopped, with time and length.";
    type Args = NoArgs;
    type Output = Vec<MediaStatus>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<MediaStatus>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<MediaStatus> {
    let media = app.state::<MediaHub>();
    media.statuses(Instant::now())
}

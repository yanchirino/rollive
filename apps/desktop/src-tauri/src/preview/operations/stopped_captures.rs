use super::super::preview_handle::PreviewHandle;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use rollive_scene::SourceId;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct StoppedCaptures;

impl Operation<AppHandle> for StoppedCaptures {
    const NAME: &'static str = "stopped_captures";
    const DESCRIPTION: &'static str = "Sources whose capture the system stopped.";
    type Args = NoArgs;
    type Output = Vec<SourceId>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<SourceId>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<SourceId> {
    let preview = app.state::<PreviewHandle>();
    preview.stopped()
}

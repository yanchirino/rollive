use super::super::preview_handle::PreviewHandle;
use super::super::source_size::SourceSize;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::preview::commands::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct SourceSizes;

impl Operation<AppHandle> for SourceSizes {
    const NAME: &'static str = "source_sizes";
    const DESCRIPTION: &'static str = "The size in pixels of each source as it renders now.";
    type Args = NoArgs;
    type Output = Vec<SourceSize>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<SourceSize>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<SourceSize> {
    let state = app.state::<PreviewHandle>();
    state.source_sizes()
}

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::preview::PreviewHandle;
#[allow(unused_imports)]
use crate::setups::support::*;
use rollive_scene::TransitionId;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct UnreadableTransitions;

impl Operation<AppHandle> for UnreadableTransitions {
    const NAME: &'static str = "unreadable_transitions";
    const DESCRIPTION: &'static str = "Stingers whose file is missing or unreadable.";
    type Args = NoArgs;
    type Output = Vec<TransitionId>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<TransitionId>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<TransitionId> {
    let preview = app.state::<PreviewHandle>();
    preview.transition().unreadable()
}

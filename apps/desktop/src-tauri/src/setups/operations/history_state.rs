use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::HistoryState;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetHistoryState;

impl Operation<AppHandle> for GetHistoryState {
    const NAME: &'static str = "history_state";
    const DESCRIPTION: &'static str = "Whether there is an edit to undo or redo.";
    type Args = NoArgs;
    type Output = HistoryState;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<HistoryState, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> HistoryState {
    let state = app.state::<SetupState>();
    let service = lock(&state);
    HistoryState {
        can_undo: service.can_undo(),
        can_redo: service.can_redo(),
    }
}

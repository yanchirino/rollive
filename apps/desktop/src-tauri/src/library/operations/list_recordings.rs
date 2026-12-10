use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::library::support::folder;
use crate::setups::support::SetupState;
use rollive_output::{RecordingInfo, scan};
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ListRecordings;

impl Operation<AppHandle> for ListRecordings {
    const NAME: &'static str = "list_recordings";
    const DESCRIPTION: &'static str =
        "Lists the recordings in the library with their size and length.";
    type Args = NoArgs;
    type Output = Vec<RecordingInfo>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<RecordingInfo>, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<Vec<RecordingInfo>, String> {
    let setups = app.state::<SetupState>();
    scan(&folder(&app, &setups)?).map_err(|e| e.to_string())
}

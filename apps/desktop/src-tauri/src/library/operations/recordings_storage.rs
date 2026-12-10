use super::super::storage::{StorageInfo, folder_storage};
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::library::support::folder;
use crate::setups::support::SetupState;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct RecordingsStorage;

impl Operation<AppHandle> for RecordingsStorage {
    const NAME: &'static str = "recordings_storage";
    const DESCRIPTION: &'static str = "Free and used space where recordings are saved.";
    type Args = NoArgs;
    type Output = StorageInfo;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<StorageInfo, OperationError> {
        perform(app.clone()).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Result<StorageInfo, String> {
    let setups = app.state::<SetupState>();
    folder_storage(&folder(&app, &setups)?).map_err(|e| e.to_string())
}

use rollive_setup::SetupSummary;
use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug)]
pub struct ListSetups;

impl Operation<AppHandle> for ListSetups {
    const NAME: &'static str = "list_setups";
    const DESCRIPTION: &'static str = "Lists the saved setups.";
    type Args = NoArgs;
    type Output = Vec<SetupSummary>;

    fn run(app: &AppHandle, _: NoArgs) -> Result<Self::Output, OperationError> {
        Ok(lock(&app.state::<SetupState>()).list()?)
    }
}

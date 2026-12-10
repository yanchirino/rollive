use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DuplicateSetupArgs {
    pub name: String,
    pub copy_name: String,
}

#[derive(Debug)]
pub struct DuplicateSetup;

impl Operation<AppHandle> for DuplicateSetup {
    const NAME: &'static str = "duplicate_setup";
    const DESCRIPTION: &'static str = "Saves a copy of a setup under a new name.";
    type Args = DuplicateSetupArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: DuplicateSetupArgs) -> Result<Setup, OperationError> {
        Ok(lock(&app.state::<SetupState>()).duplicate(&args.name, &args.copy_name)?)
    }
}

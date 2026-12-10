use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RenameSetupArgs {
    pub from: String,
    pub to: String,
}

#[derive(Debug)]
pub struct RenameSetup;

impl Operation<AppHandle> for RenameSetup {
    const NAME: &'static str = "rename_setup";
    const DESCRIPTION: &'static str = "Renames a setup.";
    type Args = RenameSetupArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: RenameSetupArgs) -> Result<Setup, OperationError> {
        Ok(lock(&app.state::<SetupState>()).rename(&args.from, &args.to)?)
    }
}

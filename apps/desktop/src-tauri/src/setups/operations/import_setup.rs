use std::path::PathBuf;

use rollive_setup::Setup;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ImportSetupArgs {
    pub file: PathBuf,
}

#[derive(Debug)]
pub struct ImportSetup;

impl Operation<AppHandle> for ImportSetup {
    const NAME: &'static str = "import_setup";
    const DESCRIPTION: &'static str = "Adds a setup from an exported file, without opening it.";
    type Args = ImportSetupArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: ImportSetupArgs) -> Result<Setup, OperationError> {
        Ok(lock(&app.state::<SetupState>()).import(&args.file)?)
    }
}

use std::path::PathBuf;

use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ExportSetupArgs {
    pub name: String,
    pub file: PathBuf,
}

#[derive(Debug)]
pub struct ExportSetup;

impl Operation<AppHandle> for ExportSetup {
    const NAME: &'static str = "export_setup";
    const DESCRIPTION: &'static str = "Writes a setup to a file that another machine can import.";
    type Args = ExportSetupArgs;
    type Output = ();

    fn run(app: &AppHandle, args: ExportSetupArgs) -> Result<(), OperationError> {
        Ok(lock(&app.state::<SetupState>()).export(&args.name, &args.file)?)
    }
}

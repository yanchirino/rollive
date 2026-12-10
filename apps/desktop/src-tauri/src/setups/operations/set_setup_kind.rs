use rollive_setup::{Setup, SetupKind};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SetSetupKindArgs {
    pub kind: SetupKind,
}

#[derive(Debug)]
pub struct SetSetupKind;

impl Operation<AppHandle> for SetSetupKind {
    const NAME: &'static str = "set_setup_kind";
    const DESCRIPTION: &'static str =
        "Sets what the open setup is for: streaming, recording or a call with guests.";
    type Args = SetSetupKindArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetSetupKindArgs) -> Result<Setup, OperationError> {
        Ok(lock(&app.state::<SetupState>()).set_kind(args.kind)?)
    }
}

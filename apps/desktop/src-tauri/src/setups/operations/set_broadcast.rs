use rollive_setup::{BroadcastInfo, Setup};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SetBroadcastArgs {
    pub broadcast: BroadcastInfo,
}

#[derive(Debug)]
pub struct SetBroadcast;

impl Operation<AppHandle> for SetBroadcast {
    const NAME: &'static str = "set_broadcast";
    const DESCRIPTION: &'static str =
        "Sets the title, categories and privacy each broadcast of the open setup announces.";
    type Args = SetBroadcastArgs;
    type Output = Setup;

    fn run(app: &AppHandle, args: SetBroadcastArgs) -> Result<Setup, OperationError> {
        Ok(lock(&app.state::<SetupState>()).set_broadcast(args.broadcast)?)
    }
}

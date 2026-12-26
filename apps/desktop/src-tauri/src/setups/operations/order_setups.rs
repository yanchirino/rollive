use rollive_setup::SetupSummary;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct OrderSetupsArgs {
    pub names: Vec<String>,
}

#[derive(Debug)]
pub struct OrderSetups;

impl Operation<AppHandle> for OrderSetups {
    const NAME: &'static str = "order_setups";
    const DESCRIPTION: &'static str =
        "Lists the saved setups in the order of `names`, first to last; returns the new list.";
    type Args = OrderSetupsArgs;
    type Output = Vec<SetupSummary>;

    fn run(app: &AppHandle, args: OrderSetupsArgs) -> Result<Self::Output, OperationError> {
        Ok(lock(&app.state::<SetupState>()).reorder(&args.names)?)
    }
}

use super::super::ext_catalog::ExtCatalog;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RemoveExtensionArgs {
    pub id: String,
}

#[derive(Debug)]
pub struct RemoveExtension;

impl Operation<AppHandle> for RemoveExtension {
    const NAME: &'static str = "remove_extension";
    const DESCRIPTION: &'static str = "Uninstalls an extension.";
    type Args = RemoveExtensionArgs;
    type Output = ();

    fn run(app: &AppHandle, args: RemoveExtensionArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, id: String) -> Result<(), String> {
    let catalog = app.state::<ExtCatalog>();
    catalog.remove(&id).map_err(|e| e.to_string())
}

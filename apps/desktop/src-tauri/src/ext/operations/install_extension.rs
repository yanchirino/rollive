use super::super::ext_catalog::ExtCatalog;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use rollive_ext::Manifest;
use schemars::JsonSchema;
use serde::Deserialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct InstallExtensionArgs {
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct InstallExtension;

impl Operation<AppHandle> for InstallExtension {
    const NAME: &'static str = "install_extension";
    const DESCRIPTION: &'static str = "Installs an extension from a file.";
    type Args = InstallExtensionArgs;
    type Output = Manifest;

    fn run(
        app: &AppHandle,
        args: InstallExtensionArgs,
    ) -> std::result::Result<Manifest, OperationError> {
        perform(app.clone(), args.path).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, path: PathBuf) -> Result<Manifest, String> {
    let catalog = app.state::<ExtCatalog>();
    catalog.install(&path).map_err(|e| e.to_string())
}

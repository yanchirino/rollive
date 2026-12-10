use super::super::ext_catalog::ExtCatalog;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use rollive_ext::Manifest;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct Extensions;

impl Operation<AppHandle> for Extensions {
    const NAME: &'static str = "extensions";
    const DESCRIPTION: &'static str = "Lists the installed extensions and whether each is on.";
    type Args = NoArgs;
    type Output = Vec<Manifest>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<Manifest>, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> Vec<Manifest> {
    let catalog = app.state::<ExtCatalog>();
    catalog.manifests()
}

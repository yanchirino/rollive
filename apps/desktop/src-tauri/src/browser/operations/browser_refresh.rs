use super::super::browser_hub::BrowserHub;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use rollive_scene::SourceId;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BrowserRefreshArgs {
    pub source: SourceId,
}

#[derive(Debug)]
pub struct BrowserRefresh;

impl Operation<AppHandle> for BrowserRefresh {
    const NAME: &'static str = "browser_refresh";
    const DESCRIPTION: &'static str = "Reloads a web page source.";
    type Args = BrowserRefreshArgs;
    type Output = ();

    fn run(app: &AppHandle, args: BrowserRefreshArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId) {
    let browser = app.state::<BrowserHub>();
    browser.refresh(source);
}

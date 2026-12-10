use super::super::browser_hub::BrowserHub;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use rollive_scene::{BrowserEvent, SourceId};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BrowserInteractArgs {
    pub source: SourceId,
    pub event: BrowserEvent,
}

#[derive(Debug)]
pub struct BrowserInteract;

impl Operation<AppHandle> for BrowserInteract {
    const NAME: &'static str = "browser_interact";
    const DESCRIPTION: &'static str = "Sends a click, scroll or key press to a web page source.";
    type Args = BrowserInteractArgs;
    type Output = ();

    fn run(app: &AppHandle, args: BrowserInteractArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.source, args.event);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, source: SourceId, event: BrowserEvent) {
    let browser = app.state::<BrowserHub>();
    browser.interact(source, &event);
}

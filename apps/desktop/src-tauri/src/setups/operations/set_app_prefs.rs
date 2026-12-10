use super::super::error::Result;
use crate::catalog::{Operation, OperationError};
use crate::logs::LogHandle;
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::AppPrefs;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetAppPrefsArgs {
    pub prefs: AppPrefs,
}

#[derive(Debug)]
pub struct SetAppPrefs;

impl Operation<AppHandle> for SetAppPrefs {
    const NAME: &'static str = "set_app_prefs";
    const DESCRIPTION: &'static str = "Saves the app-wide preferences.";
    type Args = SetAppPrefsArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SetAppPrefsArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.prefs).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, prefs: AppPrefs) -> Result<()> {
    let state = app.state::<SetupState>();
    let logs = app.state::<LogHandle>();
    logs.set_level(prefs.log_level);
    let (remote, mcp_enabled) = (prefs.remote, prefs.mcp_enabled);
    lock(&state).set_prefs(prefs)?;
    crate::remote::configure(&app, remote);
    crate::mcp::configure(&app, mcp_enabled);
    Ok(())
}

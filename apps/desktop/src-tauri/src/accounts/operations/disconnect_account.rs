use super::super::credentials::forget_tokens;
use super::super::link_account::unlink_account;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use crate::keychain::Keychain;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::{AppPrefs, Platform};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DisconnectAccountArgs {
    pub platform: Platform,
}

#[derive(Debug)]
pub struct DisconnectAccount;

impl Operation<AppHandle> for DisconnectAccount {
    const NAME: &'static str = "disconnect_account";
    const DESCRIPTION: &'static str = "Signs out of a streaming platform account.";
    type Args = DisconnectAccountArgs;
    type Output = AppPrefs;

    fn run(
        app: &AppHandle,
        args: DisconnectAccountArgs,
    ) -> std::result::Result<AppPrefs, OperationError> {
        perform(app.clone(), args.platform).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, platform: Platform) -> Result<AppPrefs, String> {
    let setups = app.state::<SetupState>();
    forget_tokens(platform).map_err(|e| e.to_string())?;
    let mut service = lock(&setups);
    let mut destinations = service.prefs().destinations.clone();
    for id in unlink_account(&mut destinations, platform) {
        Keychain.set_key(id, "").map_err(|e| e.to_string())?;
    }
    service
        .set_app_destinations(destinations)
        .map_err(|e| e.to_string())
}

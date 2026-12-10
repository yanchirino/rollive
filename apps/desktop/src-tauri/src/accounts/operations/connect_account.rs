use super::super::credentials::store_token;
use super::super::link_account::link_account;
use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use crate::keychain::Keychain;
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_auth::{Provider, authorize};
use rollive_setup::{AppPrefs, Platform};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConnectAccountArgs {
    pub platform: Platform,
}

#[derive(Debug)]
pub struct ConnectAccount;

impl Operation<AppHandle> for ConnectAccount {
    const NAME: &'static str = "connect_account";
    const DESCRIPTION: &'static str = "Signs in with the platform, then makes its shared destination stream with the account's key.";
    type Args = ConnectAccountArgs;
    type Output = AppPrefs;

    fn run(
        app: &AppHandle,
        args: ConnectAccountArgs,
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
    let provider = Provider::of(platform).ok_or("platform has no account")?;
    let token = authorize(&provider, |url| {
        let _ = app.opener().open_url(url, None::<&str>);
    })
    .map_err(|e| e.to_string())?;
    store_token(platform, &token).map_err(|e| e.to_string())?;
    let account = with_api(platform, rollive_broadcast::Api::account).map_err(|e| e.to_string())?;
    let mut service = lock(&setups);
    let mut destinations = service.prefs().destinations.clone();
    let id = link_account(&mut destinations, platform, &account);
    Keychain
        .set_key(id, &account.key)
        .map_err(|e| e.to_string())?;
    service
        .set_app_destinations(destinations)
        .map_err(|e| e.to_string())
}

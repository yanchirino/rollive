use super::super::service::configure;
use crate::catalog::{Operation, OperationError};
use crate::keychain::{Keychain, SecretName};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetRemotePasswordArgs {
    pub password: String,
}

#[derive(Debug)]
pub struct SetRemotePassword;

impl Operation<AppHandle> for SetRemotePassword {
    const NAME: &'static str = "set_remote_password";
    const DESCRIPTION: &'static str =
        "Stores the password in the keychain and restarts the server with it.";
    type Args = SetRemotePasswordArgs;
    type Output = ();

    fn run(
        app: &AppHandle,
        args: SetRemotePasswordArgs,
    ) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.password).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, password: String) -> Result<(), String> {
    let setups = app.state::<SetupState>();
    Keychain
        .set_secret(SecretName::RemotePassword, &password)
        .map_err(|e| e.to_string())?;
    let settings = lock(&setups).prefs().remote;
    configure(&app, settings);
    Ok(())
}

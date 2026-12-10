use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use crate::keychain::{Keychain, SecretName};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetTunnelTokenArgs {
    pub token: String,
}

#[derive(Debug)]
pub struct SetTunnelToken;

impl Operation<AppHandle> for SetTunnelToken {
    const NAME: &'static str = "set_tunnel_token";
    const DESCRIPTION: &'static str =
        "Stores the named-tunnel token in the system keychain; it never goes back to the webview.";
    type Args = SetTunnelTokenArgs;
    type Output = ();

    fn run(_: &AppHandle, args: SetTunnelTokenArgs) -> std::result::Result<(), OperationError> {
        perform(args.token).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(token: String) -> Result<(), String> {
    Keychain
        .set_secret(SecretName::CloudflareTunnel, &token)
        .map_err(|e| e.to_string())
}

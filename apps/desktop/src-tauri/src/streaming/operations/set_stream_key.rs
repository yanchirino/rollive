use crate::catalog::{Operation, OperationError};
use crate::keychain::Keychain;
#[allow(unused_imports)]
use crate::streaming::support::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;
use uuid::Uuid;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetStreamKeyArgs {
    pub id: Uuid,
    pub key: String,
}

#[derive(Debug)]
pub struct SetStreamKey;

impl Operation<AppHandle> for SetStreamKey {
    const NAME: &'static str = "set_stream_key";
    const DESCRIPTION: &'static str =
        "Saves a destination's stream key in the keychain; it can never be read back.";
    type Args = SetStreamKeyArgs;
    type Output = ();

    fn run(_: &AppHandle, args: SetStreamKeyArgs) -> std::result::Result<(), OperationError> {
        perform(args.id, args.key).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(id: Uuid, key: String) -> Result<(), String> {
    Keychain.set_key(id, &key).map_err(|e| e.to_string())
}

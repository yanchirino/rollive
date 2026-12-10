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
pub struct HasStreamKeyArgs {
    pub id: Uuid,
}

#[derive(Debug)]
pub struct HasStreamKey;

impl Operation<AppHandle> for HasStreamKey {
    const NAME: &'static str = "has_stream_key";
    const DESCRIPTION: &'static str = "Whether a destination has a stream key saved.";
    type Args = HasStreamKeyArgs;
    type Output = bool;

    fn run(_: &AppHandle, args: HasStreamKeyArgs) -> std::result::Result<bool, OperationError> {
        Ok(perform(args.id))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(id: Uuid) -> bool {
    !Keychain.key(id).is_empty()
}

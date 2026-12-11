use super::super::endpoints::Endpoints;
use crate::accounts::account_token;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::chat::support::{ActionsState, targets};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Platform;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SendChatArgs {
    pub text: String,
    pub platforms: Vec<Platform>,
}

#[derive(Debug)]
pub struct SendChat;

impl Operation<AppHandle> for SendChat {
    const NAME: &'static str = "send_chat";
    const DESCRIPTION: &'static str =
        "Posts `text` to the chat of every followed destination on `platforms`.";
    type Args = SendChatArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SendChatArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.text, args.platforms).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, text: String, platforms: Vec<Platform>) -> Result<(), String> {
    let setups = app.state::<SetupState>();
    let actions = app.state::<ActionsState>();
    let mut actions = lock(&actions);
    // One platform refusing must not keep the message from the others.
    let mut failed = Vec::new();
    for platform in platforms {
        for target in targets(&setups, platform) {
            if let Err(error) =
                actions.send(&Endpoints::live(), &target, &account_token(platform), &text)
            {
                failed.push(format!("{platform:?}: {error}"));
            }
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

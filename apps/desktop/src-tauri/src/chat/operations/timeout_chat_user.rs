use super::super::endpoints::Endpoints;
use crate::accounts::account_token;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::chat::support::{ActionsState, clear_author, targets};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::Platform;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TimeoutChatUserArgs {
    pub platform: Platform,
    pub author_id: String,
}

#[derive(Debug)]
pub struct TimeoutChatUser;

impl Operation<AppHandle> for TimeoutChatUser {
    const NAME: &'static str = "timeout_chat_user";
    const DESCRIPTION: &'static str = "Times out a user in a platform's live chat.";
    type Args = TimeoutChatUserArgs;
    type Output = ();

    fn run(app: &AppHandle, args: TimeoutChatUserArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.platform, args.author_id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, platform: Platform, author_id: String) -> Result<(), String> {
    let setups = app.state::<SetupState>();
    let actions = app.state::<ActionsState>();
    let mut actions = lock(&actions);
    for target in targets(&setups, platform) {
        actions
            .timeout(
                &Endpoints::live(),
                &target,
                &account_token(platform),
                &author_id,
            )
            .map_err(|e| e.to_string())?;
        clear_author(&app, &mut actions, &target, &author_id);
    }
    Ok(())
}

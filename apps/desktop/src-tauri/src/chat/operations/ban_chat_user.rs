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
pub struct BanChatUserArgs {
    pub platform: Platform,
    pub author_id: String,
}

#[derive(Debug)]
pub struct BanChatUser;

impl Operation<AppHandle> for BanChatUser {
    const NAME: &'static str = "ban_chat_user";
    const DESCRIPTION: &'static str = "Bans a user from the YouTube live chat for good.";
    type Args = BanChatUserArgs;
    type Output = ();

    fn run(app: &AppHandle, args: BanChatUserArgs) -> std::result::Result<(), OperationError> {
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
            .ban(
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

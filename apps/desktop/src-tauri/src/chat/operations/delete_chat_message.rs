use super::super::endpoints::Endpoints;
use crate::accounts::account_token;
use crate::catalog::{Operation, OperationError};
use crate::chat::publish;
#[allow(unused_imports)]
use crate::chat::support::{ActionsState, targets};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_chat::ChatUpdate;
use rollive_setup::Platform;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DeleteChatMessageArgs {
    pub platform: Platform,
    pub id: String,
}

#[derive(Debug)]
pub struct DeleteChatMessage;

impl Operation<AppHandle> for DeleteChatMessage {
    const NAME: &'static str = "delete_chat_message";
    const DESCRIPTION: &'static str = "Deletes a message from a platform's live chat.";
    type Args = DeleteChatMessageArgs;
    type Output = ();

    fn run(
        app: &AppHandle,
        args: DeleteChatMessageArgs,
    ) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.platform, args.id).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, platform: Platform, id: String) -> Result<(), String> {
    let setups = app.state::<SetupState>();
    let actions = app.state::<ActionsState>();
    let mut actions = lock(&actions);
    for target in targets(&setups, platform) {
        actions
            .delete(&Endpoints::live(), &target, &account_token(platform), &id)
            .map_err(|e| e.to_string())?;
    }
    drop(actions);
    // YouTube does not report deletions on its chat stream, so the panel is told here.
    publish(&app, ChatUpdate::Deleted { platform, id });
    Ok(())
}

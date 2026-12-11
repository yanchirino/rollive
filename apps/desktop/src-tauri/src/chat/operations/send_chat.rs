use super::super::endpoints::Endpoints;
use crate::accounts::{account_token, renew_token};
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::chat::support::{ActionsState, targets};
use crate::chat::{ChatDelivery, publish};
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_broadcast::BroadcastError;
use rollive_chat::{ChatError, ChatReach, ChatUpdate};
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
    const DESCRIPTION: &'static str = "Posts `text` to the chat of every followed destination on `platforms` and reports how \
         each platform took it.";
    type Args = SendChatArgs;
    type Output = Vec<ChatDelivery>;

    fn run(
        app: &AppHandle,
        args: SendChatArgs,
    ) -> std::result::Result<Vec<ChatDelivery>, OperationError> {
        Ok(perform(app.clone(), args.text, args.platforms))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, text: String, platforms: Vec<Platform>) -> Vec<ChatDelivery> {
    let setups = app.state::<SetupState>();
    let actions = app.state::<ActionsState>();
    let mut actions = lock(&actions);
    platforms
        .into_iter()
        .map(|platform| {
            let token = account_token(platform);
            let mut send = |token: &str| {
                targets(&setups, platform)
                    .iter()
                    .find_map(|target| actions.send(&Endpoints::live(), target, token, &text).err())
            };
            let mut failure = send(&token);
            if matches!(failure, Some(ChatError::Api(BroadcastError::Unauthorized)))
                && let Some(renewed) = renew_token(platform)
            {
                failure = send(&renewed.access_token);
            }
            let reach = match &failure {
                None => Some(ChatReach::Open),
                Some(ChatError::Api(BroadcastError::Unauthorized)) => Some(ChatReach::Expired),
                Some(ChatError::NoLiveChat | ChatError::Ended) => Some(ChatReach::NotLive),
                Some(_) => None,
            };
            if let Some(reach) = reach {
                publish(&app, ChatUpdate::Reach { platform, reach });
            }
            let error = failure.map(|error| error.to_string());
            if let Some(error) = &error {
                tracing::warn!(?platform, %error, "chat message refused");
            }
            ChatDelivery { platform, error }
        })
        .collect()
}

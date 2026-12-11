use std::time::Instant;

use rollive_setup::Platform;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::catalog::{Operation, OperationError};
use crate::chat::HistoryState;
use crate::chat_overlay::{FeaturedQueueState, featured_changed};
use crate::shared::lock;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FeaturedMessageArgs {
    pub platform: Platform,
    pub id: String,
}

#[derive(Debug)]
pub struct FeatureChatMessage;

impl Operation<AppHandle> for FeatureChatMessage {
    const NAME: &'static str = "feature_chat_message";
    const DESCRIPTION: &'static str =
        "Puts a chat message on screen, or in line after the one showing.";
    type Args = FeaturedMessageArgs;
    type Output = ();

    fn run(app: &AppHandle, args: FeaturedMessageArgs) -> Result<(), OperationError> {
        let message = lock(&app.state::<HistoryState>())
            .messages()
            .into_iter()
            .find(|m| m.platform == args.platform && m.id == args.id)
            .ok_or_else(|| OperationError::failed("the message is no longer in the chat"))?;
        if lock(&app.state::<FeaturedQueueState>()).feature(message, Instant::now()) {
            featured_changed(app);
        }
        Ok(())
    }
}

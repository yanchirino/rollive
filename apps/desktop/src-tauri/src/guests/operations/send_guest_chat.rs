use super::super::hub::GuestHub;
use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use crate::guests::support::*;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SendGuestChatArgs {
    pub text: String,
}

#[derive(Debug)]
pub struct SendGuestChat;

impl Operation<AppHandle> for SendGuestChat {
    const NAME: &'static str = "send_guest_chat";
    const DESCRIPTION: &'static str = "Sends a message to the guests' chat.";
    type Args = SendGuestChatArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SendGuestChatArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.text);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, text: String) {
    let hub = app.state::<GuestHub>();
    hub.say(&text);
}

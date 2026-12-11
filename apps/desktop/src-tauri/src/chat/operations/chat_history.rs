use crate::catalog::{NoArgs, Operation, OperationError};
use crate::chat::HistoryState;
use crate::shared::lock;
use rollive_chat::ChatMessage;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ChatHistory;

impl Operation<AppHandle> for ChatHistory {
    const NAME: &'static str = "chat_history";
    const DESCRIPTION: &'static str = "Lists the chat lines received so far, oldest first.";
    type Args = NoArgs;
    type Output = Vec<ChatMessage>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<ChatMessage>, OperationError> {
        Ok(lock(&app.state::<HistoryState>()).messages())
    }
}

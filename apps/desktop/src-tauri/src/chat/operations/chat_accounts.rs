use crate::accounts::has_account;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::chat::support::*;
use crate::chat::{ChatAccount, HistoryState};
use crate::shared::lock;
use rollive_setup::Platform;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct ChatAccounts;

impl Operation<AppHandle> for ChatAccounts {
    const NAME: &'static str = "chat_accounts";
    const DESCRIPTION: &'static str = "Lists the linked accounts that can write in chat and whether each chat takes messages now.";
    type Args = NoArgs;
    type Output = Vec<ChatAccount>;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<Vec<ChatAccount>, OperationError> {
        Ok(perform(app))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: &AppHandle) -> Vec<ChatAccount> {
    let state = app.state::<HistoryState>();
    let history = lock(&state);
    Platform::with_accounts()
        .into_iter()
        .filter(|p| has_account(*p))
        .map(|platform| ChatAccount {
            platform,
            reach: history.reach(platform),
        })
        .collect()
}

use crate::accounts::has_account;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::chat::support::*;
use rollive_setup::Platform;
use tauri::AppHandle;

#[derive(Debug)]
pub struct ChatAccounts;

impl Operation<AppHandle> for ChatAccounts {
    const NAME: &'static str = "chat_accounts";
    const DESCRIPTION: &'static str = "Lists the platform accounts whose live chat is connected.";
    type Args = NoArgs;
    type Output = Vec<Platform>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<Platform>, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Vec<Platform> {
    Platform::with_accounts()
        .into_iter()
        .filter(|p| has_account(*p))
        .collect()
}

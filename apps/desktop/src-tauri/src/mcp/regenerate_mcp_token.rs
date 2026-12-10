use tauri::{AppHandle, Manager};

use crate::catalog::{NoArgs, Operation, OperationError};
use crate::setups::support::SetupState;
use crate::shared::lock;

#[derive(Debug)]
pub struct RegenerateMcpToken;

impl Operation<AppHandle> for RegenerateMcpToken {
    const NAME: &'static str = "regenerate_mcp_token";
    const DESCRIPTION: &'static str =
        "Replaces the agent access token; every connected agent is disconnected.";
    type Args = NoArgs;
    type Output = ();

    fn run(app: &AppHandle, _: NoArgs) -> Result<(), OperationError> {
        let enabled = lock(&app.state::<SetupState>()).prefs().mcp_enabled;
        super::regenerate_token(app, enabled);
        Ok(())
    }
}

use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::SetupState;
use crate::shared::lock;
use rollive_setup::AppPrefs;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetAppPrefs;

impl Operation<AppHandle> for GetAppPrefs {
    const NAME: &'static str = "app_prefs";
    const DESCRIPTION: &'static str =
        "The app-wide preferences: language, accessibility, remote control, agent access and more.";
    type Args = NoArgs;
    type Output = AppPrefs;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<AppPrefs, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> AppPrefs {
    let state = app.state::<SetupState>();
    lock(&state).prefs().clone()
}

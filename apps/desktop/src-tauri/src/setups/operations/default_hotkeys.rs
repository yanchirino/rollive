use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::setups::support::*;
use rollive_setup::Hotkey;
use tauri::AppHandle;

#[derive(Debug)]
pub struct DefaultHotkeys;

impl Operation<AppHandle> for DefaultHotkeys {
    const NAME: &'static str = "default_hotkeys";
    const DESCRIPTION: &'static str = "The hotkeys a new setup starts with.";
    type Args = NoArgs;
    type Output = Vec<Hotkey>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<Hotkey>, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Vec<Hotkey> {
    rollive_setup::default_hotkeys()
}

use crate::catalog::{Operation, OperationError};
#[allow(unused_imports)]
use rollive_capture::WindowInfo;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ListWindowsArgs {
    pub show_hidden: bool,
    pub show_empty_names: bool,
}

#[derive(Debug)]
pub struct ListWindows;

impl Operation<AppHandle> for ListWindows {
    const NAME: &'static str = "list_windows";
    const DESCRIPTION: &'static str = "Lists the windows that can be captured.";
    type Args = ListWindowsArgs;
    type Output = Vec<WindowInfo>;

    fn run(
        _: &AppHandle,
        args: ListWindowsArgs,
    ) -> std::result::Result<Vec<WindowInfo>, OperationError> {
        perform(args.show_hidden, args.show_empty_names).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(show_hidden: bool, show_empty_names: bool) -> Result<Vec<WindowInfo>, String> {
    rollive_capture::windows(show_hidden, show_empty_names).map_err(|e| e.to_string())
}

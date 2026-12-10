use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use tauri::AppHandle;

#[derive(Debug)]
pub struct ListFonts;

impl Operation<AppHandle> for ListFonts {
    const NAME: &'static str = "list_fonts";
    const DESCRIPTION: &'static str = "Lists the fonts installed on the system, for text sources.";
    type Args = NoArgs;
    type Output = Vec<rollive_content::FontFamily>;

    fn run(
        _: &AppHandle,
        _: NoArgs,
    ) -> std::result::Result<Vec<rollive_content::FontFamily>, OperationError> {
        Ok(tauri::async_runtime::block_on(perform()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
async fn perform() -> Vec<rollive_content::FontFamily> {
    tauri::async_runtime::spawn_blocking(rollive_content::system_font_families)
        .await
        .unwrap_or_default()
}
